use crate::BaseGroups;

/// The parameters Odoo's `res.config.settings` reads on its fields. Each one
/// tells `execute()` where the value of a setting goes:
///
/// - `config_parameter`: a system parameter (`ir.config_parameter`) with this key;
/// - `implied_group` (with `group`, `base.group_user` when unset, several
///   comma separated): on `group_*` booleans, the group the `group` groups imply;
/// - `default_model`: on `default_*` fields, the model whose field of the same
///   name (without `default_`) gets the value as a stored default (`ir.default`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SettingsParameters {
    pub config_parameter: Option<String>,
    pub implied_group: Option<String>,
    pub group: Option<String>,
    pub default_model: Option<String>,
}

impl SettingsParameters {
    /// The external identifiers of the groups that imply `implied_group`.
    pub fn groups(&self) -> Vec<&str> {
        self.group
            .as_deref()
            .unwrap_or(BaseGroups::INTERNAL_USER)
            .split(',')
            .map(str::trim)
            .filter(|group| !group.is_empty())
            .collect()
    }
}
