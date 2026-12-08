use serde_json::{Map, Value as Json};

use super::{FromFieldValue, ValueMismatch};
use crate::{CrisolError, Value};

/// The value of a `properties` field: a JSON object (empty when unset).
/// In a `#[model]` struct, a field of this type declares a `properties` field.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Properties(Map<String, Json>);

impl Properties {
    pub fn new(values: Map<String, Json>) -> Self {
        Self(values)
    }

    pub fn get(&self, key: &str) -> Option<&Json> {
        self.0.get(key)
    }

    pub fn values(&self) -> &Map<String, Json> {
        &self.0
    }
}

impl FromFieldValue for Properties {
    fn from_field_value(value: &Value) -> Result<Self, CrisolError> {
        match value {
            Value::Json(Json::Object(values)) => Ok(Self(values.clone())),
            Value::Null | Value::Json(Json::Null) => Ok(Self::default()),
            other => Err(ValueMismatch::error("a JSON object", other)),
        }
    }
}

impl From<Properties> for Value {
    fn from(properties: Properties) -> Self {
        Self::Json(Json::Object(properties.0))
    }
}
