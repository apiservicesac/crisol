use crisol_core::{CrisolError, FieldComputer, FieldInverse, FieldValues, Value};

pub struct FormOnlyValue;

impl FieldComputer for FormOnlyValue {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let _ = record;
        Ok(Value::Null)
    }
}

impl FieldInverse for FormOnlyValue {
    fn inverse(&self, values: &FieldValues) -> Result<FieldValues, CrisolError> {
        let _ = values;
        Ok(FieldValues::new())
    }
}
