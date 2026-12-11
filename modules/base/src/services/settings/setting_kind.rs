#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingKind {
    Default {
        model: String,
        field: String,
    },
    Group {
        groups: Vec<String>,
        implied_group: String,
    },
    Module {
        module: String,
    },
    ConfigParameter {
        key: String,
    },
    Other,
}
