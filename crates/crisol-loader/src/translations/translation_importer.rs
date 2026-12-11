use std::collections::BTreeMap;

use crisol_orm::Environment;

use crate::{
    LoaderError, PoFile, PoReference, RecordTranslationWriter, TermDictionary,
    TermTranslationWriter, TranslationOverwrite,
};

/// Collects the record translations of `.po` files and writes them in
/// bulk, like Odoo's `TranslationImporter`: whole values of translatable
/// fields (`model:`) and terms of fields translated by terms (`model_terms:`).
#[derive(Debug, Default)]
pub(crate) struct TranslationImporter {
    /// (model, field) → external identifier → language → translation.
    model_translations: BTreeMap<(String, String), BTreeMap<String, BTreeMap<String, String>>>,
    /// (model, field) → external identifier → term translations.
    term_translations: BTreeMap<(String, String), BTreeMap<String, TermDictionary>>,
}

impl TranslationImporter {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Adds the translated entries of a file read for `language`; a later
    /// file overrides an earlier one.
    pub(crate) fn load(&mut self, file: &PoFile, language: &str) {
        for entry in file.entries.iter().filter(|entry| entry.is_translated()) {
            for reference in &entry.references {
                match reference {
                    PoReference::Model {
                        model,
                        field,
                        xml_id,
                    } => {
                        self.model_translations
                            .entry((model.clone(), field.clone()))
                            .or_default()
                            .entry(xml_id.clone())
                            .or_default()
                            .insert(language.to_owned(), entry.translation.clone());
                    }
                    PoReference::ModelTerms {
                        model,
                        field,
                        xml_id,
                    } => {
                        self.term_translations
                            .entry((model.clone(), field.clone()))
                            .or_default()
                            .entry(xml_id.clone())
                            .or_default()
                            .insert(&entry.source, language, &entry.translation);
                    }
                    PoReference::Code { .. } => {}
                }
            }
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.model_translations.is_empty() && self.term_translations.is_empty()
    }

    pub(crate) async fn save(
        self,
        environment: &mut Environment,
        overwrite: TranslationOverwrite,
    ) -> Result<(), LoaderError> {
        RecordTranslationWriter::write(environment, self.model_translations, overwrite).await?;
        TermTranslationWriter::write(environment, self.term_translations, overwrite).await
    }
}
