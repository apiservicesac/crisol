#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleDataFile {
    pub path: String,
    pub content: String,
}

impl ModuleDataFile {
    pub fn new(path: &str, content: &str) -> Self {
        Self {
            path: path.to_owned(),
            content: content.to_owned(),
        }
    }
}
