use crisol_core::ExternalIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingKind {
    Default {
        model: String,
        field: String,
    },
    Group {
        groups: Vec<ExternalIdentifier>,
        implied_group: ExternalIdentifier,
    },
    Module {
        module: String,
    },
    ConfigParameter {
        key: String,
    },
    Other,
}
