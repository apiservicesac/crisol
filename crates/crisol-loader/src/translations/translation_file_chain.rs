use crisol_core::LanguageChain;
use crisol_orm::ModuleTranslationFile;

/// The `.po` files that make up a language, in Odoo's order: the base
/// language first, then the regional ones, each later file overriding the
/// earlier ones. `es_PE` reads `es.po`, `es_419.po`, then `es_PE.po`; each
/// of them from `i18n/` and then from `i18n_extra/`.
pub struct TranslationFileChain;

impl TranslationFileChain {
    pub(crate) const FOLDERS: [&'static str; 2] = ["i18n", "i18n_extra"];

    /// `es_PE` → `["es", "es_419", "es_PE"]`, `zh_HK` → `["zh", "zh_TW", "zh_HK"]`.
    pub fn languages(language: &str) -> Vec<String> {
        LanguageChain::of(language).file_order().to_vec()
    }

    /// The module's files for a language, in reading order.
    pub fn files<'a>(
        files: &'a [ModuleTranslationFile],
        language: &str,
    ) -> Vec<&'a ModuleTranslationFile> {
        let mut chain = Vec::new();
        for file_language in Self::languages(language) {
            for folder in Self::FOLDERS {
                chain.extend(files.iter().filter(|file| {
                    file.folder() == folder && file.language() == Some(file_language.as_str())
                }));
            }
        }
        chain
    }
}
