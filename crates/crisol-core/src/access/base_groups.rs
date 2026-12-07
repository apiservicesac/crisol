/// External identifiers of the groups `base` defines that code checks by
/// name, wherever it lives (kernel crates, the server, modules).
pub struct BaseGroups;

impl BaseGroups {
    /// Internal User: every employee using the back office.
    pub const INTERNAL_USER: &'static str = "base.group_user";
    /// Administration / Settings.
    pub const SYSTEM: &'static str = "base.group_system";
    /// Administration / Access Rights.
    pub const ACCESS_RIGHTS: &'static str = "base.group_erp_manager";
    /// Technical Features, shown in developer mode only.
    pub const TECHNICAL_FEATURES: &'static str = "base.group_no_one";
}
