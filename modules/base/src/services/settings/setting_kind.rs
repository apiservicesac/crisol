/// Where `res.config.settings` saves a field, by Odoo's naming convention
/// (`_get_classified_fields`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingKind {
    /// `default_<field>` with `default_model`: a stored default of that field.
    Default { model: String, field: String },
    /// `group_<name>` with `implied_group`: the groups imply it while it is on.
    Group {
        groups: Vec<String>,
        implied_group: String,
    },
    /// `module_<name>`: the module is installed while it is on.
    Module { module: String },
    /// A field with `config_parameter`: a system parameter.
    ConfigParameter { key: String },
    /// Anything else: saved by a module's `set_values`, read by its `get_values`.
    Other,
}
