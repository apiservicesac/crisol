use crisol_orm::SchemaReport;

#[derive(Debug, Default)]
pub struct InstallReport {
    pub schema: SchemaReport,
    pub modules: Vec<String>,
    pub identifiers_renamed: u64,
    pub migrations_run: usize,
    pub records_created: usize,
    pub records_updated: usize,
    pub orphans_removed: Vec<String>,
    pub reflection_removed: usize,
    pub orphans_kept: Vec<(String, String)>,
}
