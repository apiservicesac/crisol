use std::collections::HashMap;

use crisol_orm::{MessageTranslator, Module};

use crisol_core::CodeTerm;

use crate::{LoaderError, ModuleTranslations};

/// The translation files of every available module, parsed once: the
/// source of record translations loaded into the database and of the
/// server's code messages, read at runtime (Odoo `code_translations`).
#[derive(Debug, Clone, Default)]
pub struct TranslationCatalog {
    modules: HashMap<String, ModuleTranslations>,
}

impl TranslationCatalog {
    pub fn from_modules(modules: &[&dyn Module]) -> Result<Self, LoaderError> {
        let mut catalog = Self::default();
        for module in modules {
            let name = module.manifest().name;
            let translations = ModuleTranslations::parse(&name, module.translation_files())?;
            catalog.modules.insert(name, translations);
        }
        Ok(catalog)
    }

    pub fn module(&self, name: &str) -> Option<&ModuleTranslations> {
        self.modules.get(name)
    }

    /// A server message in a language; the source text when untranslated.
    pub fn code_message(&self, term: &CodeTerm, language: &str) -> String {
        self.modules
            .get(term.module)
            .and_then(|translations| translations.code_message(language, term.source))
            .unwrap_or(term.source)
            .to_owned()
    }

    /// A message raised by any module's code, found by its source text, in a
    /// language; the source text when no module translates it.
    pub fn message(&self, source: &str, language: &str) -> String {
        self.modules
            .values()
            .find_map(|translations| translations.code_message(language, source))
            .unwrap_or(source)
            .to_owned()
    }
}

impl MessageTranslator for TranslationCatalog {
    fn translate(&self, term: &CodeTerm, language: &str) -> String {
        self.code_message(term, language)
    }
}
