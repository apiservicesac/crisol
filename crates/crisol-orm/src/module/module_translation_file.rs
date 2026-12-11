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

    pub fn folder(&self) -> &str {
        self.path.rsplit_once('/').map_or("", |(folder, _)| folder)
    }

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
