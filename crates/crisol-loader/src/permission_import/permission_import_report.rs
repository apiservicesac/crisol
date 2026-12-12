use crisol_core::ExternalIdentifier;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PermissionImportReport {
    pub created: usize,
    pub updated: usize,
    pub skipped: usize,
    pub warnings: Vec<String>,
    pub identifiers: Vec<ExternalIdentifier>,
}
