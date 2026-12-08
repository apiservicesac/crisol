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
            (FieldKind::Boolean, Json::Bool(flag)) => Self::Boolean(*flag),
            (FieldKind::Boolean, Json::Null) => Self::Boolean(false),
            (_, Json::Null) | (_, Json::Bool(false)) => Self::Null,
            (FieldKind::Char | FieldKind::Text | FieldKind::Html, Json::String(text)) => {
                Self::Text(text.clone())
            }
            (FieldKind::Selection(options), Json::String(text)) => {
                // A selection without options takes them from a method; the
                // ORM checks those when the value is written.
                if !options.is_empty() && !options.iter().any(|option| &option.value == text) {
                    return Err(CrisolError::Validation(format!(
                        "`{text}` is not an allowed option"
                    )));
                }
                Self::Text(text.clone())
            }
            (FieldKind::Integer | FieldKind::Many2one { .. }, Json::Number(number)) => {
                Self::Integer(number.as_i64().ok_or_else(invalid)?)
            }
            (FieldKind::Many2one { .. }, Json::Array(pair)) => {
                Self::Integer(pair.first().and_then(Json::as_i64).ok_or_else(invalid)?)
            }
            (FieldKind::Float, Json::Number(number)) => {
                Self::Float(number.as_f64().ok_or_else(invalid)?)
            }
            (FieldKind::Monetary, Json::Number(number)) => Self::Decimal(
                number
                    .to_string()
                    .parse::<Decimal>()
                    .map_err(|_| invalid())?,
            ),
            (FieldKind::Monetary, Json::String(text)) => {
                Self::Decimal(text.parse::<Decimal>().map_err(|_| invalid())?)
            }
            (FieldKind::Date | FieldKind::DateTime, Json::String(text)) => Self::Text(text.clone()),
            (FieldKind::Json, other) => Self::Json(other.clone()),
            (FieldKind::Properties, Json::Object(_)) => Self::Json(json.clone()),
            (FieldKind::Binary | FieldKind::Image { .. }, Json::String(text)) => {
                if ContentHash::is_valid(text) {
                    Self::Text(text.clone())
                } else {
                    Self::Bytes(STANDARD.decode(text).map_err(|_| invalid())?)
                }
            }
            (FieldKind::One2many { .. } | FieldKind::Many2many { .. }, Json::Array(items)) => {
                Self::Ids(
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
        matches!(self, Self::Null)
    }

    pub fn as_integer(&self) -> Option<i64> {
        match self {
            Self::Integer(number) => Some(*number),
            _ => None,
        }
    }

    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }

    pub fn as_decimal(&self) -> Option<Decimal> {
        match self {
            Self::Decimal(number) => Some(*number),
            Self::Integer(number) => Some(Decimal::from(*number)),
            _ => None,
        }
    }

    /// JSON representation used by the API (Odoo style: null becomes `false`,
    /// bytes become base64).
    pub fn to_json(&self) -> serde_json::Value {
        match self {
            Self::Null => serde_json::Value::Bool(false),
            Self::Boolean(flag) => serde_json::Value::Bool(*flag),
            Self::Integer(number) => serde_json::Value::from(*number),
            Self::Float(number) => serde_json::Value::from(*number),
            Self::Decimal(number) => serde_json::Value::String(number.normalize().to_string()),
            Self::Text(text) => serde_json::Value::String(text.clone()),
            Self::Date(date) => serde_json::Value::String(date.to_string()),
            Self::DateTime(moment) => serde_json::Value::String(moment.to_rfc3339()),
            Self::Json(json) => json.clone(),
            Self::Bytes(content) => serde_json::Value::String(STANDARD.encode(content)),
            Self::Ids(ids) => serde_json::Value::from(ids.clone()),
            Self::Children(children) => {
                serde_json::Value::Array(children.iter().map(FieldValues::to_json).collect())
            }
        }
    }
}

impl From<&str> for Value {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

impl From<String> for Value {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<i64> for Value {
    fn from(number: i64) -> Self {
        Self::Integer(number)
    }
}

impl From<bool> for Value {
    fn from(flag: bool) -> Self {
        Self::Boolean(flag)
    }
}

impl From<Vec<u8>> for Value {
    fn from(content: Vec<u8>) -> Self {
        Self::Bytes(content)
    }
}

impl From<Decimal> for Value {
    fn from(number: Decimal) -> Self {
        Self::Decimal(number)
    }
}
