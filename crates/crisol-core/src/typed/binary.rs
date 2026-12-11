use std::fmt;

use super::{FromFieldValue, ValueMismatch};
use crate::{CrisolError, Value};

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Binary(String);

impl Binary {
    pub fn new(reference: &str) -> Self {
        Self(reference.to_owned())
    }

    pub fn reference(&self) -> &str {
        &self.0
    }
}

impl FromFieldValue for Binary {
    fn from_field_value(value: &Value) -> Result<Self, CrisolError> {
        match value {
            Value::Text(reference) => Ok(Self(reference.clone())),
            other => Err(ValueMismatch::error("a content reference", other)),
        }
    }
}

impl fmt::Debug for Binary {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Binary({})", self.0)
    }
}
