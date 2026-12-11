use crate::{CrisolError, Value};

pub(crate) struct ValueMismatch;

impl ValueMismatch {
    pub(crate) fn error(expected: &str, found: &Value) -> CrisolError {
        CrisolError::Validation(format!("expected {expected}, found {found:?}"))
    }
}
