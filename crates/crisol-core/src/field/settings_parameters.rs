use crate::{CrisolError, ExternalIdentifier};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SettingsParameters {
    pub config_parameter: Option<String>,
    pub implied_group: Option<String>,
    pub group: Option<String>,
    pub default_model: Option<String>,
}

impl SettingsParameters {
    pub fn groups(&self) -> Result<Option<Vec<ExternalIdentifier>>, CrisolError> {
        let Some(groups) = &self.group else {
            return Ok(None);
        };
        groups
            .split(',')
            .map(str::trim)
            .filter(|group| !group.is_empty())
            .map(ExternalIdentifier::parse)
            .collect::<Result<_, _>>()
            .map(Some)
    }
}
