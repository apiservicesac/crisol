use crate::PoReference;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PoEntry {
    pub modules: Vec<String>,
    pub comments: Vec<String>,
    pub references: Vec<PoReference>,
    pub flags: Vec<String>,
    pub context: Option<String>,
    pub source: String,
    pub translation: String,
}

impl PoEntry {
    pub const SERVER_CODE_COMMENT: &'static str = "crisol-python";
    // Translation files written by other tools mark server code this way.
    pub const IMPORTED_SERVER_CODE_COMMENT: &'static str = "odoo-python";

    pub fn new(source: &str, translation: &str) -> Self {
        Self {
            source: source.to_owned(),
            translation: translation.to_owned(),
            ..Self::default()
        }
    }

    pub(crate) fn is_header(&self) -> bool {
        self.source.is_empty() && self.context.is_none()
    }

    pub fn is_translated(&self) -> bool {
        !self.translation.is_empty()
    }

    pub fn is_server_code(&self) -> bool {
        self.has_comment(Self::SERVER_CODE_COMMENT)
            || self.has_comment(Self::IMPORTED_SERVER_CODE_COMMENT)
    }

    pub fn has_comment(&self, comment: &str) -> bool {
        self.comments.iter().any(|existing| existing == comment)
    }
}
