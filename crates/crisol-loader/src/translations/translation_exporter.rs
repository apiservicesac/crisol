use std::collections::BTreeMap;

use crisol_core::{CodeTerm, FieldKind};
use crisol_orm::{Module, Registry};
use crisol_views::{ArchTerms, DataFileParser, DataValue};

use crate::{
    CsvDataReader, DataFileLoader, ExportedRecord, ExternalIdentifier, LoaderError, ModelReflector,
    PoEntry, PoFile, PoReader, PoReference, TranslationFileChain, TranslationLookup,
};

/// Builds the `.pot` template of a module, or its `.po` file for one
/// language, in Odoo's format: one entry per source text with every
/// reference to it, sorted by source.
///
/// - `model:` references: the labels of the models and fields the module
///   declares or extends (`ir.model`, `ir.model.fields`,
///   `ir.model.fields.selection`), and the translatable values of the
///   records its data files create or write (menus, actions, countries...);
/// - `model_terms:` references: the terms of its views;
/// - `code:` references: the server messages declared for the module.
///
/// A `.po` takes its translations from the module's current files of that
/// language (`i18n/<lang>.po`, then `i18n_extra/<lang>.po`), by reference or
/// by source text; references of one source translated differently get an
/// entry each, told apart by `msgctxt`.
/// The file of a base language (`es`) lists every entry; a regional one
/// (`es_419`, `es_PE`) only the entries it translates, what differs from
/// the files before it in the chain.
pub struct TranslationExporter;

impl TranslationExporter {
    pub(crate) const PROJECT: &'static str = "Crisol";

    pub fn export(
        registry: &Registry,
        modules: &[&dyn Module],
        module_name: &str,
        code_terms: &[CodeTerm],
        language: Option<&str>,
    ) -> Result<String, LoaderError> {
        let mut entries: BTreeMap<String, PoEntry> = BTreeMap::new();
        Self::reflection_entries(registry, module_name, &mut entries);
        for (xml_id, record) in Self::records(registry, modules)? {
            if record.modules.contains(module_name) {
                Self::record_entries(registry, &xml_id, &record, &mut entries);
            }
        }
        for term in code_terms.iter().filter(|term| term.module == module_name) {
            let entry = Self::entry(&mut entries, term.source);
            entry.references.push(PoReference::code(term.path));
            entry.comments.push(PoEntry::SERVER_CODE_COMMENT.to_owned());
        }
        let lookup = match language {
            Some(language) => Some(Self::translations(modules, module_name, language)?),
            None => None,
        };
        let regional = language.is_some_and(|language| language.contains('_'));
        let mut file = PoFile {
            header_comments: vec![
                format!("Translation of {}.", Self::PROJECT),
                "This file contains the translation of the following modules:".to_owned(),
                format!("\t* {module_name}"),
                String::new(),
            ],
            metadata: Self::metadata(language),
            entries: Vec::with_capacity(entries.len()),
        };
        for (source, mut entry) in entries {
            if source.trim().is_empty() {
                continue;
            }
            entry.modules = vec![module_name.to_owned()];
            entry.references.sort();
            entry.references.dedup();
            entry.comments.sort();
            entry.comments.dedup();
            let Some(lookup) = &lookup else {
                file.entries.push(entry);
                continue;
            };
            for split in Self::split_by_translation(entry, lookup) {
                if !(regional && split.translation.is_empty()) {
                    file.entries.push(split);
                }
            }
        }
        Ok(crate::PoWriter::write(&file))
    }

    /// One entry per translation of the source: the main one without
    /// context, and one with `msgctxt` (its first record or file) for each
    /// group of references translated differently, so homonyms keep their
    /// own translations.
    fn split_by_translation(entry: PoEntry, lookup: &TranslationLookup) -> Vec<PoEntry> {
        let shared = lookup.of_source(&entry.source);
        let mut groups: BTreeMap<String, Vec<PoReference>> = BTreeMap::new();
        let mut unassigned = Vec::new();
        for reference in &entry.references {
            match lookup.of_reference(reference, &entry.source).or(shared) {
                Some(translation) => groups
                    .entry(translation.to_owned())
                    .or_default()
                    .push(reference.clone()),
                None => unassigned.push(reference.clone()),
            }
        }
        let main = shared.map(str::to_owned).or_else(|| {
            groups
                .iter()
                .max_by_key(|(_, references)| references.len())
                .map(|(translation, _)| translation.clone())
        });
        let mut main_references = groups
            .remove(main.as_deref().unwrap_or_default())
            .unwrap_or_default();
        main_references.extend(unassigned);
        main_references.sort();
        let mut split = vec![PoEntry {
            references: main_references,
            translation: main.unwrap_or_default(),
            ..entry.clone()
        }];
        for (translation, references) in groups {
            let context = match &references[0] {
                PoReference::Code { path } => path.clone(),
                PoReference::Model { xml_id, .. } | PoReference::ModelTerms { xml_id, .. } => {
                    xml_id.clone()
                }
            };
            split.push(PoEntry {
                context: Some(context),
                references,
                translation,
                ..entry.clone()
            });
        }
        split
    }

    fn metadata(language: Option<&str>) -> Vec<(String, String)> {
        let mut metadata = vec![
            ("Project-Id-Version".to_owned(), Self::PROJECT.to_owned()),
            ("Report-Msgid-Bugs-To".to_owned(), String::new()),
            ("Last-Translator".to_owned(), String::new()),
            ("Language-Team".to_owned(), String::new()),
        ];
        if let Some(language) = language {
            metadata.push(("Language".to_owned(), language.to_owned()));
        }
        metadata.extend([
            ("MIME-Version".to_owned(), "1.0".to_owned()),
            (
                "Content-Type".to_owned(),
                "text/plain; charset=UTF-8".to_owned(),
            ),
            ("Content-Transfer-Encoding".to_owned(), String::new()),
            ("Plural-Forms".to_owned(), String::new()),
        ]);
        metadata
    }

    fn entry<'a>(entries: &'a mut BTreeMap<String, PoEntry>, source: &str) -> &'a mut PoEntry {
        entries
            .entry(source.to_owned())
            .or_insert_with(|| PoEntry::new(source, ""))
    }

    /// Labels of the models and fields the module declares or extends.
    fn reflection_entries(
        registry: &Registry,
        module_name: &str,
        entries: &mut BTreeMap<String, PoEntry>,
    ) {
        for schema in registry.models() {
            if schema.modules.iter().any(|module| module == module_name) {
                let xml_id = format!(
                    "{module_name}.{}",
                    ModelReflector::model_xml_name(&schema.name)
                );
                Self::entry(entries, &schema.description)
                    .references
                    .push(PoReference::model(
                        ModelReflector::MODEL_MODEL,
                        "name",
                        &xml_id,
                    ));
            }
            for field in schema.fields() {
                if !schema
                    .field_modules(&field.name)
                    .iter()
                    .any(|module| module == module_name)
                {
                    continue;
                }
                let xml_id = format!(
                    "{module_name}.{}",
                    ModelReflector::field_xml_name(&schema.name, &field.name)
                );
                Self::entry(entries, &field.string)
                    .references
                    .push(PoReference::model(
                        ModelReflector::FIELD_MODEL,
                        "field_description",
                        &xml_id,
                    ));
                if !field.help.is_empty() {
                    Self::entry(entries, &field.help)
                        .references
                        .push(PoReference::model(
                            ModelReflector::FIELD_MODEL,
                            "help",
                            &xml_id,
                        ));
                }
                if let FieldKind::Selection(options) = &field.kind {
                    for option in options {
                        let xml_id = format!(
                            "{module_name}.{}",
                            ModelReflector::selection_xml_name(
                                &schema.name,
                                &field.name,
                                &option.value
                            )
                        );
                        Self::entry(entries, &option.label)
                            .references
                            .push(PoReference::model(
                                ModelReflector::SELECTION_MODEL,
                                "name",
                                &xml_id,
                            ));
                    }
                }
            }
        }
    }

    /// The translatable values of a record: whole values and view terms.
    fn record_entries(
        registry: &Registry,
        xml_id: &str,
        record: &ExportedRecord,
        entries: &mut BTreeMap<String, PoEntry>,
    ) {
        let Ok(schema) = registry.model(&record.model) else {
            return;
        };
        for (field_name, value) in &record.values {
            let Ok(field) = schema.field(field_name) else {
                continue;
            };
            match value {
                DataValue::Xml(arch) if field.translation.is_by_terms() => {
                    for term in ArchTerms::extract(arch) {
                        Self::entry(entries, &term)
                            .references
                            .push(PoReference::model_terms(&record.model, field_name, xml_id));
                    }
                }
                DataValue::Text(text)
                    if field.translation.is_translated() && !field.translation.is_by_terms() =>
                {
                    Self::entry(entries, text)
                        .references
                        .push(PoReference::model(&record.model, field_name, xml_id));
                }
                _ => {}
            }
        }
    }

    /// Every data record of the installed modules, with the translatable
    /// values the last data file that writes them leaves.
    fn records(
        registry: &Registry,
        modules: &[&dyn Module],
    ) -> Result<BTreeMap<String, ExportedRecord>, LoaderError> {
        let mut records: BTreeMap<String, ExportedRecord> = BTreeMap::new();
        for name in registry.module_order() {
            let Some(module) = modules
                .iter()
                .find(|module| &module.manifest().name == name)
            else {
                continue;
            };
            for file in module.data_files() {
                let parsed = if CsvDataReader::is_csv(&file.path) {
                    CsvDataReader::read(&file.path, &file.content)?
                } else {
                    DataFileParser::parse(&file.content)?.records
                };
                for data_record in parsed {
                    let Ok(schema) = registry.model(&data_record.model) else {
                        continue;
                    };
                    let xml_id = ExternalIdentifier::parse(&data_record.xml_id, name)?.to_string();
                    let record = records.entry(xml_id).or_default();
                    record.model = data_record.model.clone();
                    record.modules.insert(name.clone());
                    for data_field in data_record
                        .fields
                        .iter()
                        .filter(|data_field| data_field.language.is_none())
                    {
                        let field_name =
                            DataFileLoader::stored_field(&data_record.model, &data_field.name);
                        if schema
                            .field(field_name)
                            .is_ok_and(|field| field.translation.is_translated())
                        {
                            record
                                .values
                                .insert(field_name.to_owned(), data_field.value.clone());
                        }
                    }
                }
            }
        }
        Ok(records)
    }

    /// The translations of the module's files of exactly `language`.
    fn translations(
        modules: &[&dyn Module],
        module_name: &str,
        language: &str,
    ) -> Result<TranslationLookup, LoaderError> {
        let mut lookup = TranslationLookup::default();
        let Some(module) = modules
            .iter()
            .find(|module| module.manifest().name == module_name)
        else {
            return Ok(lookup);
        };
        let files = module.translation_files();
        for folder in TranslationFileChain::FOLDERS {
            for file in files
                .iter()
                .filter(|file| file.folder() == folder && file.language() == Some(language))
            {
                let path = format!("{module_name}/{}", file.path);
                lookup.add(&PoReader::read(&path, &file.content)?);
            }
        }
        Ok(lookup)
    }
}
