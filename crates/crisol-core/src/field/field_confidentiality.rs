#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FieldConfidentiality {
    #[default]
    Public,
    Sensitive,
    Secret,
}

impl FieldConfidentiality {
    pub fn is_sensitive(self) -> bool {
        self == Self::Sensitive
    }

    pub fn is_secret(self) -> bool {
        self == Self::Secret
    }
}
