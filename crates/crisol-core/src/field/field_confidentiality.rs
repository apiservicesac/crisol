/// Who may see a field's values besides the superuser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FieldConfidentiality {
    #[default]
    Public,
    /// Hidden from everyone (password hashes, tokens): never read, searched,
    /// sent to AI agents nor exported outside `as_superuser`.
    Sensitive,
    /// A credential the server keeps in clear to use it (an SMTP password,
    /// a gateway key): written like any field, never written to logs
    /// (tracking values) and never sent back to clients.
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
