use std::fmt;
use std::marker::PhantomData;

use super::{FromFieldValue, ModelName, ValueMismatch};
use crate::{CrisolError, Value};

pub struct Many2many<M: ModelName> {
    ids: Vec<i64>,
    model: PhantomData<fn() -> M>,
}

impl<M: ModelName> Many2many<M> {
    pub fn new(ids: Vec<i64>) -> Self {
        Self {
            ids,
            model: PhantomData,
        }
    }

    pub fn ids(&self) -> &[i64] {
        &self.ids
    }
}

impl<M: ModelName> FromFieldValue for Many2many<M> {
    fn from_field_value(value: &Value) -> Result<Self, CrisolError> {
        match value {
            Value::Ids(ids) => Ok(Self::new(ids.clone())),
            Value::Null => Ok(Self::new(Vec::new())),
            other => Err(ValueMismatch::error(&format!("`{}` ids", M::NAME), other)),
        }
    }
}

impl<M: ModelName> Clone for Many2many<M> {
    fn clone(&self) -> Self {
        Self::new(self.ids.clone())
    }
}

impl<M: ModelName> PartialEq for Many2many<M> {
    fn eq(&self, other: &Self) -> bool {
        self.ids == other.ids
    }
}

impl<M: ModelName> Eq for Many2many<M> {}

impl<M: ModelName> Default for Many2many<M> {
    fn default() -> Self {
        Self::new(Vec::new())
    }
}

impl<M: ModelName> fmt::Debug for Many2many<M> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Many2many<{}>({:?})", M::NAME, self.ids)
    }
}
