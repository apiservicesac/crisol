use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};

use super::ViewMode;

pub(crate) struct ViewModeComputer;

impl FieldComputer for ViewModeComputer {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let inherits = record
            .get("inherit_id")
            .and_then(Value::as_integer)
            .is_some();
        let mode = if inherits {
            ViewMode::Extension
        } else {
            ViewMode::Primary
        };
        Ok(mode.into())
    }
}
