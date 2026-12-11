use std::collections::{BTreeMap, BTreeSet};

use crisol_orm::sql::{ColumnValues, SqlIdentifier, SqlParameters, SqlStatement, TranslatedText};
use crisol_orm::{Environment, ModelSchema};
use crisol_views::{ArchTerms, XmlDocumentParser, XmlDocumentWriter, XmlElement};
use serde_json::{Map, Value as Json};
use sqlx::Row;

use crate::{ExternalIdentifierStore, LoaderError, TermDictionary, TranslationOverwrite};

/// Writes `model_terms:` translations, like Odoo: each record's `en_US`
/// value is translated term by term for every imported language, starting
/// from the translations it already has (paired term by term), and the
/// languages that change are merged in with one UPDATE per model and field.
pub(crate) struct TermTranslationWriter;

impl TermTranslationWriter {
    /// (model, field) → external identifier → term translations.
    pub(crate) async fn write(
        environment: &mut Environment,
        translations: BTreeMap<(String, String), BTreeMap<String, TermDictionary>>,
        overwrite: TranslationOverwrite,
    ) -> Result<(), LoaderError> {
        let registry = environment.registry().clone();
        let data_table = registry
            .model(ExternalIdentifierStore::MODEL)?
            .table
            .clone();
        for ((model, field_name), records) in translations {
            let Ok(schema) = registry.model(&model) else {
                continue;
            };
            if !schema
                .field(&field_name)
                .is_ok_and(|field| field.translation.is_by_terms() && field.has_column())
            {
                continue;
            }
            let stored =
                Self::stored(environment, schema, &field_name, &data_table, &records).await?;
            let mut ids = Vec::new();
            let mut values = Vec::new();
            for (record_id, xml_id, value, noupdate) in stored {
                let Some(record_terms) = records.get(&xml_id) else {
                    continue;
                };
                let keep_existing = noupdate && overwrite == TranslationOverwrite::UpdatableRecords;
                if let Some(changed) = Self::translate(&value, record_terms, keep_existing) {
                    ids.push(Some(record_id));
                    values.push(Some(Json::Object(changed)));
                }
            }
            if ids.is_empty() {
                continue;
            }
            let mut parameters = SqlParameters::new();
            let ids = parameters.push_array(ColumnValues::Integer(ids));
            let values = parameters.push_array(ColumnValues::Json(values));
            let column = SqlIdentifier::quote(&field_name)?;
            let sql = format!(
                "UPDATE {table} AS m SET {column} = m.{column} || changed.value \
                 FROM unnest({ids}::bigint[], {values}::jsonb[]) AS changed(id, value) \
                 WHERE m.id = changed.id",
                table = SqlIdentifier::quote(&schema.table)?,
            );
            environment
                .execute(SqlStatement::new(sql, parameters))
                .await?;
        }
        Ok(())
    }

    /// `(id, module.name, value, noupdate)` of the records named in the import.
    async fn stored(
        environment: &mut Environment,
        schema: &ModelSchema,
        field_name: &str,
        data_table: &str,
        records: &BTreeMap<String, TermDictionary>,
    ) -> Result<Vec<(i64, String, Json, bool)>, LoaderError> {
        let mut modules = Vec::with_capacity(records.len());
        let mut names = Vec::with_capacity(records.len());
        for (module, name) in records.keys().filter_map(|xml_id| xml_id.split_once('.')) {
            modules.push(Some(module.to_owned()));
            names.push(Some(name.to_owned()));
        }
        let mut parameters = SqlParameters::new();
        let model = parameters.push_text(&schema.name);
        let modules = parameters.push_array(ColumnValues::Text(modules));
        let names = parameters.push_array(ColumnValues::Text(names));
        let sql = format!(
            "SELECT m.id, imd.module || '.' || imd.name, m.{column}, imd.noupdate \
             FROM {table} AS m \
             JOIN {data} AS imd ON imd.res_id = m.id AND imd.model = {model} \
             JOIN unnest({modules}::text[], {names}::text[]) AS input(module, name) \
                 ON imd.module = input.module AND imd.name = input.name \
             WHERE m.{column} IS NOT NULL",
            column = SqlIdentifier::quote(field_name)?,
            table = SqlIdentifier::quote(&schema.table)?,
            data = SqlIdentifier::quote(data_table)?,
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let mut stored = Vec::with_capacity(rows.len());
        for row in rows {
            stored.push((
                row.try_get::<i64, _>(0)?,
                row.try_get::<String, _>(1)?,
                row.try_get::<Json, _>(2)?,
                row.try_get::<Option<bool>, _>(3)?.unwrap_or(false),
            ));
        }
        Ok(stored)
    }

    /// The languages whose translated value changes. Imported terms win,
    /// unless `keep_existing`, where the record's own translations win.
    fn translate(
        value: &Json,
        imported: &TermDictionary,
        keep_existing: bool,
    ) -> Option<Map<String, Json>> {
        let source = value
            .get(TranslatedText::SOURCE_LANGUAGE)
            .and_then(Json::as_str)?;
        let source_arch = XmlDocumentParser::parse(source).ok()?;
        let languages = imported.languages();
        let mut dictionary = Self::existing_dictionary(&source_arch, value, &languages);
        for (term, language, translation) in imported.entries() {
            let existing = dictionary.get(term, language);
            if !keep_existing || existing.is_none_or(|existing| existing == term) {
                dictionary.insert(term, language, translation);
            }
        }
        let mut changed = Map::new();
        for language in languages {
            let translated = ArchTerms::translate(&source_arch, &mut |term: &str| {
                dictionary.get(term, &language).map(str::to_owned)
            });
            let translated = XmlDocumentWriter::write(&translated);
            if value.get(&language).and_then(Json::as_str) != Some(translated.as_str()) {
                changed.insert(language, Json::String(translated));
            }
        }
        (!changed.is_empty()).then_some(changed)
    }

    /// The translations a record already has, read term by term in
    /// parallel with its source value.
    fn existing_dictionary(
        source_arch: &XmlElement,
        value: &Json,
        languages: &BTreeSet<String>,
    ) -> TermDictionary {
        let source_terms = ArchTerms::extract(source_arch);
        let mut dictionary = TermDictionary::default();
        for language in languages {
            let Some(translated_arch) = value
                .get(language)
                .and_then(Json::as_str)
                .and_then(|text| XmlDocumentParser::parse(text).ok())
            else {
                continue;
            };
            let translated_terms = ArchTerms::extract(&translated_arch);
            if translated_terms.len() != source_terms.len() {
                continue;
            }
            for (term, translation) in source_terms.iter().zip(&translated_terms) {
                dictionary.insert(term, language, translation);
            }
        }
        dictionary
    }
}
