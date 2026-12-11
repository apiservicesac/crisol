use std::fmt;

use super::{FromFieldValue, ValueMismatch};
use crate::{CrisolError, Value};

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Image(String);

impl Image {
    pub fn new(reference: &str) -> Self {
        Self(reference.to_owned())
    }

    pub fn reference(&self) -> &str {
        &self.0
    }
}

impl FromFieldValue for Image {
    fn from_field_value(value: &Value) -> Result<Self, CrisolError> {
        match value {
            Value::Text(reference) => Ok(Self(reference.clone())),
            other => Err(ValueMismatch::error("a content reference", other)),
        }
    }
}

impl fmt::Debug for Image {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Image({})", self.0)
    }
}
