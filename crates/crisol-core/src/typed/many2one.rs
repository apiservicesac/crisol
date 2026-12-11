use std::fmt;
use std::marker::PhantomData;

use super::{FromFieldValue, ModelName, ValueMismatch};
use crate::{CrisolError, Value};

pub struct Many2one<M: ModelName> {
    id: Option<i64>,
    model: PhantomData<fn() -> M>,
}

impl<M: ModelName> Many2one<M> {
    pub fn new(id: Option<i64>) -> Self {
        Self {
            id,
            model: PhantomData,
        }
    }

    pub fn id(&self) -> Option<i64> {
        self.id
    }
}

impl<M: ModelName> FromFieldValue for Many2one<M> {
    fn from_field_value(value: &Value) -> Result<Self, CrisolError> {
        match value {
            Value::Integer(id) => Ok(Self::new(Some(*id))),
            Value::Null => Ok(Self::new(None)),
            other => Err(ValueMismatch::error(&format!("a `{}` id", M::NAME), other)),
        }
    }
}

impl<M: ModelName> Clone for Many2one<M> {
    fn clone(&self) -> Self {
        Self::new(self.id)
    }
}

impl<M: ModelName> PartialEq for Many2one<M> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl<M: ModelName> Eq for Many2one<M> {}

impl<M: ModelName> Default for Many2one<M> {
    fn default() -> Self {
        Self::new(None)
    }
}

impl<M: ModelName> fmt::Debug for Many2one<M> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Many2one<{}>({:?})", M::NAME, self.id)
    }
}
