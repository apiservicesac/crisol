use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};

use crate::models::PaperPageSize;

pub struct PaperPrintWidth;

impl FieldComputer for PaperPrintWidth {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let (width, _) = PaperPageSize::of(record);
        Ok(Value::Float(width))
    }
}
