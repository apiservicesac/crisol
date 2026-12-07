use crate::ExternalIdentifier;

/// What an import of Odoo permissions did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PermissionImportReport {
    pub created: usize,
    pub updated: usize,
    pub skipped: usize,
    /// Rows that were skipped, left inactive or may grant more than in Odoo.
    pub warnings: Vec<String>,
    /// The external identifiers of the permissions created or updated.
    pub identifiers: Vec<ExternalIdentifier>,
}
