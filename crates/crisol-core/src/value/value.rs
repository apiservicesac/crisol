use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde_json::Value as Json;

use super::FieldValues;
use crate::{ContentHash, CrisolError, FieldKind};

/// A dynamically typed field value, as stored in a record.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Boolean(bool),
    Integer(i64),
    Float(f64),
    Decimal(Decimal),
    Text(String),
    Date(NaiveDate),
    DateTime(DateTime<Utc>),
    Json(serde_json::Value),
    /// Raw content written to a binary or image field.
    Bytes(Vec<u8>),
    /// Ids of a one2many or many2many field.
    Ids(Vec<i64>),
    /// New child records for a one2many field, created with their parent.
    Children(Vec<FieldValues>),
}

impl Value {
    /// The value of API or domain JSON for a field of this kind. Follows
    /// Odoo: `false` means "no value" for every non-boolean field. Binary
    /// fields take base64 content, or an existing content reference (64 hex
    /// digits) to reuse stored content.
    pub fn from_json(kind: &FieldKind, json: &Json) -> Result<Self, CrisolError> {
        let invalid =
            || CrisolError::Validation(format!("{json} is not a valid {} value", kind.type_name()));
        Ok(match (kind, json) {
            (FieldKind::Boolean, Json::Bool(flag)) => Value::Boolean(*flag),
            (FieldKind::Boolean, Json::Null) => Value::Boolean(false),
            (_, Json::Null) | (_, Json::Bool(false)) => Value::Null,
            (FieldKind::Char | FieldKind::Text | FieldKind::Html, Json::String(text)) => {
                Value::Text(text.clone())
            }
            (FieldKind::Selection(options), Json::String(text)) => {
                // A selection without options takes them from a method; the
                // ORM checks those when the value is written.
                if !options.is_empty() && !options.iter().any(|option| &option.value == text) {
                    return Err(CrisolError::Validation(format!(
                        "`{text}` is not an allowed option"
                    )));
                }
                Value::Text(text.clone())
            }
            (FieldKind::Integer | FieldKind::Many2one { .. }, Json::Number(number)) => {
                Value::Integer(number.as_i64().ok_or_else(invalid)?)
            }
            (FieldKind::Many2one { .. }, Json::Array(pair)) => {
                Value::Integer(pair.first().and_then(Json::as_i64).ok_or_else(invalid)?)
            }
            (FieldKind::Float, Json::Number(number)) => {
                Value::Float(number.as_f64().ok_or_else(invalid)?)
            }
            (FieldKind::Monetary, Json::Number(number)) => Value::Decimal(
                number
                    .to_string()
                    .parse::<Decimal>()
                    .map_err(|_| invalid())?,
            ),
            (FieldKind::Monetary, Json::String(text)) => {
                Value::Decimal(text.parse::<Decimal>().map_err(|_| invalid())?)
            }
            (FieldKind::Date | FieldKind::DateTime, Json::String(text)) => {
                Value::Text(text.clone())
            }
            (FieldKind::Json, other) => Value::Json(other.clone()),
            (FieldKind::Properties, Json::Object(_)) => Value::Json(json.clone()),
            (FieldKind::Binary | FieldKind::Image { .. }, Json::String(text)) => {
                if ContentHash::is_valid(text) {
                    Value::Text(text.clone())
                } else {
                    Value::Bytes(STANDARD.decode(text).map_err(|_| invalid())?)
                }
            }
            (FieldKind::One2many { .. } | FieldKind::Many2many { .. }, Json::Array(items)) => {
                Value::Ids(
                    items
                        .iter()
                        .map(|item| item.as_i64().ok_or_else(invalid))
                        .collect::<Result<_, _>>()?,
                )
            }
            _ => return Err(invalid()),
        })
    }

    /// Reads a JSON list (for `in` / `not in`), or a single value as a list of one.
    pub fn list_from_json(kind: &FieldKind, json: &Json) -> Result<Vec<Self>, CrisolError> {
        match json {
            Json::Array(items) => items
                .iter()
                .map(|item| Self::from_json(kind, item))
                .collect(),
            single => Ok(vec![Self::from_json(kind, single)?]),
        }
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Value::Null)
    }

    pub fn as_integer(&self) -> Option<i64> {
        match self {
            Value::Integer(number) => Some(*number),
            _ => None,
        }
    }

    pub fn as_text(&self) -> Option<&str> {
        match self {
            Value::Text(text) => Some(text),
            _ => None,
        }
    }

    pub fn as_decimal(&self) -> Option<Decimal> {
        match self {
            Value::Decimal(number) => Some(*number),
            Value::Integer(number) => Some(Decimal::from(*number)),
            _ => None,
        }
    }

    /// JSON representation used by the API (Odoo style: null becomes `false`,
    /// bytes become base64).
    pub fn to_json(&self) -> serde_json::Value {
        match self {
            Value::Null => serde_json::Value::Bool(false),
            Value::Boolean(flag) => serde_json::Value::Bool(*flag),
            Value::Integer(number) => serde_json::Value::from(*number),
            Value::Float(number) => serde_json::Value::from(*number),
            Value::Decimal(number) => serde_json::Value::String(number.normalize().to_string()),
            Value::Text(text) => serde_json::Value::String(text.clone()),
            Value::Date(date) => serde_json::Value::String(date.to_string()),
            Value::DateTime(moment) => serde_json::Value::String(moment.to_rfc3339()),
            Value::Json(json) => json.clone(),
            Value::Bytes(content) => serde_json::Value::String(STANDARD.encode(content)),
            Value::Ids(ids) => serde_json::Value::from(ids.clone()),
            Value::Children(children) => {
                serde_json::Value::Array(children.iter().map(FieldValues::to_json).collect())
            }
        }
    }
}

impl From<&str> for Value {
    fn from(text: &str) -> Self {
        Value::Text(text.to_owned())
    }
}

impl From<String> for Value {
    fn from(text: String) -> Self {
        Value::Text(text)
    }
}

impl From<i64> for Value {
    fn from(number: i64) -> Self {
        Value::Integer(number)
    }
}

impl From<bool> for Value {
    fn from(flag: bool) -> Self {
        Value::Boolean(flag)
    }
}

impl From<Vec<u8>> for Value {
    fn from(content: Vec<u8>) -> Self {
        Value::Bytes(content)
    }
}

impl From<Decimal> for Value {
    fn from(number: Decimal) -> Self {
        Value::Decimal(number)
    }
}
