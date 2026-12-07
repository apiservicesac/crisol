use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use crisol_core::{FieldDefinition, FieldKind, Value};
use crisol_orm::ModelSchema;
use crisol_qweb::{QwebRecords, QwebValue};

/// Field values as templates see them, as Odoo gives them: relations as
/// recordsets, empty values as `False`, HTML as Markup, binaries in base64.
pub struct QwebValueConverter;

impl QwebValueConverter {
    pub fn convert(field: &FieldDefinition, value: Value) -> QwebValue {
        let comodel = Self::comodel(field);
        match (value, comodel) {
            (Value::Null, Some(comodel)) => {
                QwebValue::Records(QwebRecords::new(comodel, Vec::new()))
            }
            (Value::Null, None) => QwebValue::Boolean(false),
            (Value::Integer(id), Some(comodel)) => {
                QwebValue::Records(QwebRecords::new(comodel, vec![id]))
            }
            (Value::Ids(ids), Some(comodel)) => QwebValue::Records(QwebRecords::new(comodel, ids)),
            (Value::Text(text), _) if matches!(field.kind, FieldKind::Html) => {
                QwebValue::Markup(Arc::from(text))
            }
            (value, _) => Self::plain(value),
        }
    }

    /// A value read without its field: JSON objects, computed values.
    pub fn plain(value: Value) -> QwebValue {
        match value {
            Value::Null => QwebValue::Boolean(false),
            Value::Boolean(flag) => QwebValue::Boolean(flag),
            Value::Integer(number) => QwebValue::Integer(number),
            Value::Float(number) => QwebValue::Float(number),
            Value::Decimal(number) => QwebValue::Decimal(number),
            Value::Text(text) => QwebValue::from(text),
            Value::Date(date) => QwebValue::Date(date),
            Value::DateTime(moment) => QwebValue::DateTime(moment),
            Value::Json(json) => Self::json(json),
            Value::Bytes(content) => QwebValue::from(STANDARD.encode(content)),
            Value::Ids(ids) => QwebValue::list(ids.into_iter().map(QwebValue::Integer).collect()),
            Value::Children(_) => QwebValue::Boolean(false),
        }
    }

    fn json(json: serde_json::Value) -> QwebValue {
        match json {
            serde_json::Value::Null => QwebValue::None,
            serde_json::Value::Bool(flag) => QwebValue::Boolean(flag),
            serde_json::Value::Number(number) => match number.as_i64() {
                Some(integer) => QwebValue::Integer(integer),
                None => QwebValue::Float(number.as_f64().unwrap_or_default()),
            },
            serde_json::Value::String(text) => QwebValue::from(text),
            serde_json::Value::Array(items) => {
                QwebValue::list(items.into_iter().map(Self::json).collect())
            }
            serde_json::Value::Object(entries) => QwebValue::dict(
                entries
                    .into_iter()
                    .map(|(key, value)| (QwebValue::from(key), Self::json(value)))
                    .collect(),
            ),
        }
    }

    /// The model a field points at; `create_uid` and `write_uid` point at users.
    pub fn comodel(field: &FieldDefinition) -> Option<&str> {
        match &field.kind {
            FieldKind::Many2one { comodel, .. }
            | FieldKind::One2many { comodel, .. }
            | FieldKind::Many2many { comodel, .. } => Some(comodel),
            _ if matches!(
                field.name.as_str(),
                ModelSchema::CREATE_UID | ModelSchema::WRITE_UID
            ) =>
            {
                Some(ModelSchema::USER_MODEL)
            }
            _ => None,
        }
    }
}
