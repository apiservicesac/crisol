use crisol_orm::SchemaReport;

/// What an installation did.
#[derive(Debug, Default)]
pub struct InstallReport {
    pub schema: SchemaReport,
    pub modules: Vec<String>,
    /// External identifiers that took their new name (`ExternalIdentifierRenamer`).
    pub identifiers_renamed: u64,
    /// Versioned migrations that ran (`MigrationRunner`).
    pub migrations_run: usize,
    pub records_created: usize,
    pub records_updated: usize,
    /// Records the modules no longer ship, deleted (`OrphanCleaner`).
    pub orphans_removed: Vec<String>,
    /// Rows of `ir.model`, `ir.model.fields` and `ir.model.fields.selection`
    /// whose model, field or option left the registry, deleted.
    pub reflection_removed: usize,
    /// Records the modules no longer ship that could not be deleted, with the reason.
    pub orphans_kept: Vec<(String, String)>,
}
