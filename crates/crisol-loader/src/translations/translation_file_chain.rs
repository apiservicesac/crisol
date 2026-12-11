use crisol_core::LanguageChain;
use crisol_orm::ModuleTranslationFile;

pub struct TranslationFileChain;

impl TranslationFileChain {
    pub(crate) const FOLDERS: [&'static str; 2] = ["i18n", "i18n_extra"];

    pub fn languages(language: &str) -> Vec<String> {
        LanguageChain::of(language).file_order().to_vec()
    }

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
