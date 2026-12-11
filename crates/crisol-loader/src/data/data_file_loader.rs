use std::collections::BTreeMap;

use crisol_core::{CrisolError, FieldValues};
use crisol_orm::{Environment, ModuleDataFile};
use crisol_views::{DataFileParser, DataRecord, XmlDocumentWriter};

use crate::{
    CsvDataReader, DataValueConverter, ExternalIdentifier, ExternalIdentifierStore,
    LoadedIdentifiers, LoaderError, OdooPermissionImporter, OdooPermissionReader,
    PermissionImportReport, RecordOutcome,
};

/// Loads the `<record>` elements of a data file: creates each record the
/// first time and updates it afterwards, found by its external identifier.
/// Records created as `noupdate` are left as they are on later loads.
/// `<field name="name" lang="es">Perú</field>` sets the value of a
/// translatable field in that language. Odoo security files
/// (`ir.model.access.csv`, `ir.access.csv`, `ir.rule` and `ir.access`
/// records) become Crisol permissions through `OdooPermissionImporter`.
pub struct DataFileLoader;

impl DataFileLoader {
    /// `(model, name in data files, stored field)`: Odoo data files write
    /// views through `arch`, which stores `arch_db`.
    pub(crate) const FIELD_ALIASES: [(&'static str, &'static str, &'static str); 1] =
        [("ir.ui.view", "arch", "arch_db")];

    /// Returns `(created, updated)`; the identifiers of the file's records
    /// go to `loaded`.
    pub async fn load(
        environment: &mut Environment,
        module: &str,
        file: &ModuleDataFile,
        loaded: &mut LoadedIdentifiers,
    ) -> Result<(usize, usize), LoaderError> {
        let mut counts = (0, 0);
        let mut imported = PermissionImportReport::default();
        let records = if OdooPermissionReader::is_odoo_csv(&file.path) {
            let permissions = OdooPermissionReader::read_csv(&file.path, &file.content)?;
            OdooPermissionImporter::import(environment, module, &permissions, &mut imported)
                .await?;
            Vec::new()
        } else if CsvDataReader::is_csv(&file.path) {
            CsvDataReader::read(&file.path, &file.content)?
        } else {
            let mut root = OdooPermissionReader::parse(&file.content)?;
            let permissions = OdooPermissionReader::read_xml(&root);
            if permissions.is_empty() {
                DataFileParser::parse(&file.content)?.records
            } else {
                OdooPermissionImporter::import(environment, module, &permissions, &mut imported)
                    .await?;
                OdooPermissionReader::strip(&mut root);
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
        let identifier = ExternalIdentifier::parse(&record.xml_id, module)?;
        loaded.insert(identifier.clone());
        let existing = ExternalIdentifierStore::lookup(environment, &identifier).await?;
        if let Some((_, _, true)) = existing {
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
            Some((_, record_id, _)) => {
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

    /// The stored field a data file names, after `FIELD_ALIASES`.
    pub(crate) fn stored_field<'a>(model: &str, name: &'a str) -> &'a str {
        Self::FIELD_ALIASES
            .iter()
            .find(|(alias_model, alias, _)| *alias_model == model && *alias == name)
            .map_or(name, |(_, _, stored)| stored)
    }

    /// Writes each language's values with the environment switched to it.
    async fn write_translations(
        environment: &mut Environment,
        model: &str,
        record_id: i64,
        translations: BTreeMap<&str, FieldValues>,
    ) -> Result<(), LoaderError> {
        let original = environment.context().language().to_owned();
        for (language, values) in translations {
            environment.context_mut().set_language(language);
            let written = environment
                .browse(model, vec![record_id])
                .write(environment, values)
                .await;
            environment.context_mut().set_language(&original);
            written?;
        }
        Ok(())
    }
}
