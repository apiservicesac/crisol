use crate::PoReference;

/// One message of a `.po`/`.pot` file with its Odoo comments:
///
/// ```text
/// #. module: base
/// #. odoo-python
/// #: code:crates/crisol-server/src/serialization/value_labeler.rs:0
/// msgid "None"
/// msgstr "Sin valor"
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PoEntry {
    /// Modules named by `#. module: base` (or `#. modules: a, b`).
    pub modules: Vec<String>,
    /// Other extracted comments (`#. odoo-python`, `#. odoo-javascript`).
    pub comments: Vec<String>,
    pub references: Vec<PoReference>,
    /// `#, python-format` and the like.
    pub flags: Vec<String>,
    /// `msgctxt`, when the same source needs two translations.
    pub context: Option<String>,
    pub source: String,
    pub translation: String,
}

impl PoEntry {
    /// Code messages used by the server (Rust code in Crisol, Python in Odoo).
    pub const SERVER_CODE_COMMENT: &'static str = "odoo-python";

    pub fn new(source: &str, translation: &str) -> Self {
        Self {
            source: source.to_owned(),
            translation: translation.to_owned(),
            ..Self::default()
        }
    }

    /// The header entry (`msgid ""`) carries the file metadata.
    pub(crate) fn is_header(&self) -> bool {
        self.source.is_empty() && self.context.is_none()
    }

    pub fn is_translated(&self) -> bool {
        !self.translation.is_empty()
    }

    pub fn has_comment(&self, comment: &str) -> bool {
        self.comments.iter().any(|existing| existing == comment)
    }
}
