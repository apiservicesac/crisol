use crate::{CrisolError, Value};

/// Builds the error raised when a value cannot become the requested Rust type.
pub(crate) struct ValueMismatch;

impl ValueMismatch {
    pub(crate) fn error(expected: &str, found: &Value) -> CrisolError {
        CrisolError::Validation(format!("expected {expected}, found {found:?}"))
    }
}
