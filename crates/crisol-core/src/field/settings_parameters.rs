use crate::BaseGroups;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SettingsParameters {
    pub config_parameter: Option<String>,
    pub implied_group: Option<String>,
    pub group: Option<String>,
    pub default_model: Option<String>,
}

impl SettingsParameters {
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
