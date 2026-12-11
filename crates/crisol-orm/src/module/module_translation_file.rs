/// A translation file of a module, by its path inside the module:
/// `i18n/es.po`, `i18n_extra/es_PE.po`, or the template `i18n/base.pot`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleTranslationFile {
    pub path: String,
    pub content: String,
}

impl ModuleTranslationFile {
    pub(crate) const TRANSLATION_EXTENSION: &'static str = ".po";
    pub const TEMPLATE_EXTENSION: &'static str = ".pot";

    pub fn new(path: &str, content: &str) -> Self {
        Self {
            path: path.to_owned(),
            content: content.to_owned(),
        }
    }

    /// `i18n` or `i18n_extra`.
    pub fn folder(&self) -> &str {
        self.path.rsplit_once('/').map_or("", |(folder, _)| folder)
    }

    /// The language of a `.po` file (`es_PE` for `i18n/es_PE.po`); `None` for templates.
    pub fn language(&self) -> Option<&str> {
        self.file_name()
            .strip_suffix(Self::TRANSLATION_EXTENSION)
            .filter(|language| !language.is_empty())
    }

    pub fn is_template(&self) -> bool {
        self.file_name().ends_with(Self::TEMPLATE_EXTENSION)
    }

    fn file_name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path)
    }
}
