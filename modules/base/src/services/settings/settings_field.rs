use crisol_core::{CrisolError, FieldDefinition, FieldKind, Value};
use crisol_orm::ModelSchema;

use crate::services::SettingKind;

/// One field of `res.config.settings` with the kind of setting it is.
#[derive(Debug, Clone)]
pub struct SettingsField {
    pub name: String,
    pub kind: SettingKind,
    pub definition: FieldDefinition,
}

impl SettingsField {
    pub const DEFAULT_PREFIX: &'static str = "default_";
    pub const GROUP_PREFIX: &'static str = "group_";
    pub const MODULE_PREFIX: &'static str = "module_";
    /// The value of a selection `group_*` or `module_*` field that means on.
    pub const SELECTION_ON: &'static str = "1";
    pub const SELECTION_OFF: &'static str = "0";

    /// Every declared field of the settings model, magic fields left out,
    /// classified; a misdeclared setting is an error, as in Odoo.
    pub fn classify(schema: &ModelSchema) -> Result<Vec<Self>, CrisolError> {
        schema
            .fields()
            .iter()
            .filter(|field| !Self::is_magic(&field.name))
            .map(Self::from_definition)
            .collect()
    }

    fn is_magic(name: &str) -> bool {
        [
            ModelSchema::ID,
            ModelSchema::CREATE_DATE,
            ModelSchema::WRITE_DATE,
            ModelSchema::CREATE_UID,
            ModelSchema::WRITE_UID,
        ]
        .contains(&name)
    }

    fn from_definition(definition: &FieldDefinition) -> Result<Self, CrisolError> {
        let name = definition.name.as_str();
        let settings = &definition.settings;
        let invalid = |reason: &str| {
            CrisolError::InvalidDefinition(format!("res.config.settings.{name}: {reason}"))
        };
        let switch = matches!(
            definition.kind,
            FieldKind::Boolean | FieldKind::Selection(_)
        );
        let kind = if let Some(field) = name.strip_prefix(Self::DEFAULT_PREFIX) {
            let model = settings
                .default_model
                .clone()
                .ok_or_else(|| invalid("a default_ field needs default_model"))?;
            SettingKind::Default {
                model,
                field: field.to_owned(),
            }
        } else if name.starts_with(Self::GROUP_PREFIX) {
            let implied_group = settings
                .implied_group
                .clone()
                .ok_or_else(|| invalid("a group_ field needs implied_group"))?;
            if !switch {
                return Err(invalid("a group_ field must be a boolean or a selection"));
            }
            let groups = settings.groups().into_iter().map(str::to_owned).collect();
            SettingKind::Group {
                groups,
                implied_group,
            }
        } else if let Some(module) = name.strip_prefix(Self::MODULE_PREFIX) {
            if !switch {
                return Err(invalid("a module_ field must be a boolean or a selection"));
            }
            SettingKind::Module {
                module: module.to_owned(),
            }
        } else if let Some(key) = &settings.config_parameter {
            let storable = matches!(
                definition.kind,
                FieldKind::Boolean
                    | FieldKind::Integer
                    | FieldKind::Float
                    | FieldKind::Char
                    | FieldKind::Selection(_)
                    | FieldKind::Many2one { .. }
                    | FieldKind::DateTime
            );
            if !storable {
                return Err(invalid(
                    "a config_parameter field must be a boolean, integer, float, char, selection, many2one or datetime",
                ));
            }
            SettingKind::ConfigParameter { key: key.clone() }
        } else {
            SettingKind::Other
        };
        Ok(Self {
            name: name.to_owned(),
            kind,
            definition: definition.clone(),
        })
    }

    /// Whether a value of this field means on, for `group_*` and `module_*`.
    pub fn is_on(&self, value: &Value) -> bool {
        match value {
            Value::Boolean(flag) => *flag,
            Value::Text(text) => text == Self::SELECTION_ON,
            _ => false,
        }
    }

    /// The JSON value of a switch: a boolean, or `"1"` / `"0"` for a selection.
    pub fn switch_json(&self, on: bool) -> serde_json::Value {
        match self.definition.kind {
            FieldKind::Selection(_) => serde_json::Value::from(if on {
                Self::SELECTION_ON
            } else {
                Self::SELECTION_OFF
            }),
            _ => serde_json::Value::Bool(on),
        }
    }
}
