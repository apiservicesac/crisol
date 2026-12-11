use super::SqlIdentifier;

/// Deterministic names of indexes and constraints, within PostgreSQL's
/// 63 byte limit: `<table>__<column>_<suffix>`, hashed when too long.
pub(crate) struct ConstraintName;

impl ConstraintName {
    pub(crate) const FOREIGN_KEY_SUFFIX: &'static str = "fkey";
    pub(crate) const INDEX_SUFFIX: &'static str = "index";
    pub(crate) const TRIGRAM_SUFFIX: &'static str = "trigram";
    pub(crate) const PREFIX_SUFFIX: &'static str = "prefix";
    pub(crate) const UNIQUE_SUFFIX: &'static str = "unique";
    pub(crate) const CHECK_SUFFIX: &'static str = "check";

    pub(crate) fn of(table: &str, column: &str, suffix: &str) -> String {
        let name = format!("{table}__{column}_{suffix}");
        if name.len() <= SqlIdentifier::MAX_LENGTH {
            return name;
        }
        let checksum = name.bytes().fold(0u32, |hash, byte| {
            hash.wrapping_mul(31).wrapping_add(u32::from(byte))
        });
        format!("{}_{checksum:08x}", &name[..SqlIdentifier::MAX_LENGTH - 9])
    }
}
