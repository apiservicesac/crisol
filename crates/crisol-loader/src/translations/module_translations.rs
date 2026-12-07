use std::collections::HashMap;

use crisol_orm::ModuleTranslationFile;

use crate::{LoaderError, PoEntry, PoFile, PoReader, PoReference, TranslationFileChain};

/// The parsed translation files of one module. Each `.po` takes its
/// comments and references from the `<module>.pot` of its folder, and
/// loses the entries that template no longer has (like Odoo).
#[derive(Debug, Clone, Default)]
pub struct ModuleTranslations {
    files: Vec<ModuleTranslationFile>,
    parsed: HashMap<String, PoFile>,
    /// Server code messages of each `.po`, by file path: source → translation.
    code_messages: HashMap<String, HashMap<String, String>>,
}

impl ModuleTranslations {
    pub fn parse(module: &str, files: Vec<ModuleTranslationFile>) -> Result<Self, LoaderError> {
        let mut parsed = HashMap::with_capacity(files.len());
        for file in &files {
            parsed.insert(
                file.path.clone(),
                PoReader::read(&format!("{module}/{}", file.path), &file.content)?,
            );
        }
        let mut code_messages = HashMap::new();
        for file in files.iter().filter(|file| file.language().is_some()) {
            let template_path = format!(
                "{}/{module}{}",
                file.folder(),
                ModuleTranslationFile::TEMPLATE_EXTENSION
            );
            let template = parsed.get(&template_path).cloned();
            let Some(translations) = parsed.get_mut(&file.path) else {
                continue;
            };
            if let Some(template) = template {
                translations.merge_template(&template);
            }
            code_messages.insert(
                file.path.clone(),
                translations
                    .entries
                    .iter()
                    .filter(|entry| Self::is_server_code(entry))
                    .map(|entry| (entry.source.clone(), entry.translation.clone()))
                    .collect(),
            );
        }
        let files = files
            .into_iter()
            .map(|file| ModuleTranslationFile::new(&file.path, ""))
            .collect();
        Ok(Self {
            files,
            parsed,
            code_messages,
        })
    }

    /// The `.po` files of a language in reading order (later ones win).
    pub fn chain(&self, language: &str) -> Vec<&PoFile> {
        TranslationFileChain::files(&self.files, language)
            .into_iter()
            .filter_map(|file| self.parsed.get(&file.path))
            .collect()
    }

    /// The translation of a server message in a language, from the most specific file.
    pub fn code_message(&self, language: &str, source: &str) -> Option<&str> {
        TranslationFileChain::files(&self.files, language)
            .iter()
            .rev()
            .filter_map(|file| self.code_messages.get(&file.path))
            .find_map(|messages| messages.get(source))
            .map(String::as_str)
    }

    fn is_server_code(entry: &PoEntry) -> bool {
        entry.is_translated()
            && entry.has_comment(PoEntry::SERVER_CODE_COMMENT)
            && entry
                .references
                .iter()
                .any(|reference| matches!(reference, PoReference::Code { .. }))
    }
}
