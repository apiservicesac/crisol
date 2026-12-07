use std::fmt;

use super::{FromFieldValue, ValueMismatch};
use crate::{CrisolError, Value};

/// The value of an `html` field: sanitized markup. In a `#[model]` struct,
/// a field of this type declares an `html` field.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Html(String);

impl Html {
    pub fn new(markup: &str) -> Self {
        Self(markup.to_owned())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromFieldValue for Html {
    fn from_field_value(value: &Value) -> Result<Self, CrisolError> {
        match value {
            Value::Text(markup) => Ok(Self(markup.clone())),
            other => Err(ValueMismatch::error("HTML", other)),
        }
    }
}

impl From<Html> for Value {
    fn from(markup: Html) -> Self {
        Value::Text(markup.0)
    }
}

impl fmt::Debug for Html {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Html({:?})", self.0)
    }
}
