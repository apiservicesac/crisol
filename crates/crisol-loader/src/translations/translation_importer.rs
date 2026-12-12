use std::collections::BTreeMap;

use crisol_core::ExternalIdentifier;
use crisol_orm::Environment;

use crate::{
    LoaderError, PoFile, PoReference, RecordTranslationWriter, TermDictionary,
    TermTranslationWriter, TranslationOverwrite,
};

#[derive(Debug, Default)]
pub(crate) struct TranslationImporter {
    model_translations:
        BTreeMap<(String, String), BTreeMap<ExternalIdentifier, BTreeMap<String, String>>>,
    term_translations: BTreeMap<(String, String), BTreeMap<ExternalIdentifier, TermDictionary>>,
}

impl TranslationImporter {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn load(&mut self, file: &PoFile, language: &str) {
        for entry in file.entries.iter().filter(|entry| entry.is_translated()) {
            for reference in &entry.references {
                match reference {
                    PoReference::Model {
                        model,
                        field,
                        identifier,
                    } => {
                        self.model_translations
                            .entry((model.clone(), field.clone()))
                            .or_default()
                            .entry(identifier.clone())
                            .or_default()
                            .insert(language.to_owned(), entry.translation.clone());
                    }
                    PoReference::ModelTerms {
                        model,
                        field,
                        identifier,
                    } => {
                        self.term_translations
                            .entry((model.clone(), field.clone()))
                            .or_default()
                            .entry(identifier.clone())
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
