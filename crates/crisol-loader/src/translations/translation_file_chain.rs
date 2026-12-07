use crisol_orm::ModuleTranslationFile;

/// The `.po` files that make up a language, in Odoo's order: the base
/// language first, then the regional ones, each later file overriding the
/// earlier ones. `es_PE` reads `es.po`, `es_419.po`, then `es_PE.po`; each
/// of them from `i18n/` and then from `i18n_extra/`.
pub struct TranslationFileChain;

impl TranslationFileChain {
    pub const FOLDERS: [&'static str; 2] = ["i18n", "i18n_extra"];
    /// Spanish of Latin America: the second base of every Spanish but Spain's.
    pub const LATIN_AMERICAN_SPANISH: &'static str = "es_419";
    pub const SPAIN_SPANISH: &'static str = "es_ES";
    pub const SPANISH: &'static str = "es";
    /// Chinese of Hong Kong reads Taiwan's Chinese before its own.
    pub const HONG_KONG_CHINESE: &'static str = "zh_HK";
    pub const TAIWAN_CHINESE: &'static str = "zh_TW";

    /// `es_PE` → `["es", "es_419", "es_PE"]`, `zh_HK` → `["zh", "zh_TW", "zh_HK"]`.
    pub fn languages(language: &str) -> Vec<String> {
        let base = language.split('_').next().unwrap_or(language);
        let mut languages = vec![base.to_owned()];
        if base == Self::SPANISH
            && language != Self::SPAIN_SPANISH
            && language != Self::LATIN_AMERICAN_SPANISH
        {
            languages.push(Self::LATIN_AMERICAN_SPANISH.to_owned());
        }
        if language == Self::HONG_KONG_CHINESE {
            languages.push(Self::TAIWAN_CHINESE.to_owned());
        }
        if language != base {
            languages.push(language.to_owned());
        }
        languages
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
