use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};

use crate::models::PaperPageSize;

/// `print_page_height`: the printed page's height in millimetres.
pub struct PaperPrintHeight;

impl FieldComputer for PaperPrintHeight {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let (_, height) = PaperPageSize::of(record);
        Ok(Value::Float(height))
    }
}
