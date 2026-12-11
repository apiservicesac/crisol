use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};

use crate::models::PaperPageSize;

pub struct PaperPrintHeight;

impl FieldComputer for PaperPrintHeight {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let (_, height) = PaperPageSize::of(record);
        Ok(Value::Float(height))
    }
}
