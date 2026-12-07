use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};

/// `totp_enabled`: the user has a TOTP secret.
pub struct TotpEnabled;

impl FieldComputer for TotpEnabled {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let enabled = record
            .get("totp_secret")
            .and_then(Value::as_text)
            .is_some_and(|secret| !secret.trim().is_empty());
        Ok(Value::Boolean(enabled))
    }
}
