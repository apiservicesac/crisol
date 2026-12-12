use std::collections::BTreeMap;

use crisol_core::{CrisolError, ExternalIdentifier, FieldValues};
use crisol_orm::{Environment, ExternalIdentifierRecord, ExternalIdentifierStore, ModuleDataFile};
use crisol_views::{DataFileParser, DataRecord, XmlDocumentWriter};

use crate::{
    AccessFileImporter, AccessFileReader, CsvDataReader, DataValueConverter, LoadedIdentifiers,
    LoaderError, PermissionImportReport, RecordOutcome, View,
};

pub struct DataFileLoader;

impl DataFileLoader {
    pub(crate) const FIELD_ALIASES: [(&'static str, &'static str, &'static str); 1] =
        [(View::NAME, "arch", "arch_db")];

    pub async fn load(
        environment: &mut Environment,
        module: &str,
        file: &ModuleDataFile,
        loaded: &mut LoadedIdentifiers,
    ) -> Result<(usize, usize), LoaderError> {
        let mut counts = (0, 0);
        let mut imported = PermissionImportReport::default();
        let records = if AccessFileReader::is_access_csv(&file.path) {
            let permissions = AccessFileReader::read_csv(&file.path, &file.content)?;
            AccessFileImporter::import(environment, module, &permissions, &mut imported).await?;
            Vec::new()
        } else if CsvDataReader::is_csv(&file.path) {
            CsvDataReader::read(&file.path, &file.content)?
        } else {
            let mut root = AccessFileReader::parse(&file.content)?;
            let permissions = AccessFileReader::read_xml(&root);
            if permissions.is_empty() {
                DataFileParser::parse(&file.content)?.records
            } else {
                AccessFileImporter::import(environment, module, &permissions, &mut imported)
                    .await?;
                AccessFileReader::strip(&mut root);
                DataFileParser::parse(&XmlDocumentWriter::write(&root))?.records
            }
        };
        counts.0 += imported.created;
        counts.1 += imported.updated;
        for identifier in imported.identifiers {
            loaded.insert(identifier);
        }
        for record in &records {
            let outcome = Self::load_record(environment, module, record, loaded)
                .await
                .map_err(|error| LoaderError::Data {
                    file: format!("{module}/{}", file.path),
                    xml_id: record.xml_id.clone(),
                    reason: error.to_string(),
                })?;
            match outcome {
                RecordOutcome::Created => counts.0 += 1,
                RecordOutcome::Updated => counts.1 += 1,
                RecordOutcome::Kept => {}
            }
        }
        Ok(counts)
    }

    async fn load_record(
        environment: &mut Environment,
        module: &str,
        record: &DataRecord,
        loaded: &mut LoadedIdentifiers,
    ) -> Result<RecordOutcome, LoaderError> {
        let identifier = ExternalIdentifier::parse_in(&record.xml_id, module)?;
        loaded.insert(identifier.clone());
        let existing = ExternalIdentifierStore::lookup(environment, &identifier).await?;
        if existing.as_ref().is_some_and(|record| record.noupdate) {
            return Ok(RecordOutcome::Kept);
        }
        let registry = environment.registry().clone();
        let schema = registry.model(&record.model)?;
        let mut values = FieldValues::new();
        let mut translations: BTreeMap<&str, FieldValues> = BTreeMap::new();
        for data_field in &record.fields {
            let field_name = Self::stored_field(&record.model, &data_field.name);
            let field = schema.field(field_name)?;
            let value =
                DataValueConverter::convert(environment, field, &data_field.value, module).await?;
            match &data_field.language {
                None => values.insert(field_name, value),
                Some(_) if !field.translation.is_translated() => {
                    return Err(CrisolError::Validation(format!(
                        "field `{field_name}` is not translatable, it cannot have `lang`"
                    ))
                    .into());
                }
                Some(language) => translations
                    .entry(language.as_str())
                    .or_default()
                    .insert(field_name, value),
            }
        }
        let (record_id, outcome) = match existing {
            Some(ExternalIdentifierRecord {
                res_id: record_id, ..
            }) => {
                environment
                    .browse(&record.model, vec![record_id])
                    .write(environment, values)
                    .await?;
                (record_id, RecordOutcome::Updated)
            }
            None => {
                let created = environment.create(&record.model, vec![values]).await?;
                let record_id = created.ids()[0];
                ExternalIdentifierStore::register(
                    environment,
                    &identifier,
                    &record.model,
                    record_id,
                    record.noupdate,
                )
                .await?;
                (record_id, RecordOutcome::Created)
            }
        };
        Self::write_translations(environment, &record.model, record_id, translations).await?;
        Ok(outcome)
    }

    pub(crate) fn stored_field<'a>(model: &str, name: &'a str) -> &'a str {
        Self::FIELD_ALIASES
            .iter()
            .find(|(alias_model, alias, _)| *alias_model == model && *alias == name)
            .map_or(name, |(_, _, stored)| stored)
    }

    async fn write_translations(
        environment: &mut Environment,
        model: &str,
        record_id: i64,
        translations: BTreeMap<&str, FieldValues>,
    ) -> Result<(), LoaderError> {
        for (language, values) in translations {
            environment
                .in_language(language, async |environment| {
                    environment
                        .browse(model, vec![record_id])
                        .write(environment, values)
                        .await
                })
                .await?;
        }
        Ok(())
    }
}
