use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;

use super::ValueMismatch;
use crate::{CrisolError, Value};

/// Converts a stored field value into a Rust type.
///
/// `Null` becomes `None` for `Option<T>` and `false` for `bool` (as in Odoo);
/// any other non-optional type reading `Null` is an error.
pub trait FromFieldValue: Sized {
    fn from_field_value(value: &Value) -> Result<Self, CrisolError>;
}

impl FromFieldValue for String {
    fn from_field_value(value: &Value) -> Result<Self, CrisolError> {
        match value {
            Value::Text(text) => Ok(text.clone()),
            other => Err(ValueMismatch::error("text", other)),
        }
    }
}

impl FromFieldValue for bool {
    fn from_field_value(value: &Value) -> Result<Self, CrisolError> {
        match value {
            Value::Boolean(flag) => Ok(*flag),
            Value::Null => Ok(false),
            other => Err(ValueMismatch::error("a boolean", other)),
        }
    }
}

impl FromFieldValue for i64 {
    fn from_field_value(value: &Value) -> Result<Self, CrisolError> {
        match value {
            Value::Integer(number) => Ok(*number),
            other => Err(ValueMismatch::error("an integer", other)),
        }
    }
}

impl FromFieldValue for f64 {
    fn from_field_value(value: &Value) -> Result<Self, CrisolError> {
        match value {
            Value::Float(number) => Ok(*number),
            Value::Integer(number) => Ok(*number as Self),
            other => Err(ValueMismatch::error("a float", other)),
        }
    }
}

impl FromFieldValue for Decimal {
    fn from_field_value(value: &Value) -> Result<Self, CrisolError> {
        match value {
            Value::Decimal(number) => Ok(*number),
            Value::Integer(number) => Ok(Self::from(*number)),
            other => Err(ValueMismatch::error("a decimal", other)),
        }
    }
}

impl FromFieldValue for NaiveDate {
    fn from_field_value(value: &Value) -> Result<Self, CrisolError> {
        match value {
            Value::Date(date) => Ok(*date),
            other => Err(ValueMismatch::error("a date", other)),
        }
    }
}

impl FromFieldValue for DateTime<Utc> {
    fn from_field_value(value: &Value) -> Result<Self, CrisolError> {
        match value {
            Value::DateTime(moment) => Ok(*moment),
            other => Err(ValueMismatch::error("a datetime", other)),
        }
    }
}

/// JSON fields keep `Null` as JSON `null`.
impl FromFieldValue for serde_json::Value {
    fn from_field_value(value: &Value) -> Result<Self, CrisolError> {
        match value {
            Value::Json(json) => Ok(json.clone()),
            Value::Null => Ok(Self::Null),
            other => Err(ValueMismatch::error("JSON", other)),
        }
    }
}

impl<T: FromFieldValue> FromFieldValue for Option<T> {
    fn from_field_value(value: &Value) -> Result<Self, CrisolError> {
        match value {
            Value::Null => Ok(None),
            other => T::from_field_value(other).map(Some),
        }
    }
}
