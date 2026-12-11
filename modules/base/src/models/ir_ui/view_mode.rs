use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};

pub struct ViewMode;

impl FieldComputer for ViewMode {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let inherits = record
            .get("inherit_id")
            .and_then(Value::as_integer)
            .is_some();
        Ok(Value::from(if inherits { "extension" } else { "primary" }))
    }
}
