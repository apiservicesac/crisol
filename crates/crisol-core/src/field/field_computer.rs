use crate::{CrisolError, FieldValues, Value};

pub trait FieldComputer: Send + Sync {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError>;
}
