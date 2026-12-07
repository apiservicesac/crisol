use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};

/// The account number without spaces nor punctuation, in upper case, as
/// Odoo's `sanitize_account_number`: `pe 12-345 678` gives `PE12345678`.
pub struct SanitizedAccountNumber;

impl SanitizedAccountNumber {
    pub fn sanitize(account_number: &str) -> String {
        account_number
            .chars()
            .filter(|character| character.is_alphanumeric() || *character == '_')
            .flat_map(char::to_uppercase)
            .collect()
    }
}

impl FieldComputer for SanitizedAccountNumber {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        Ok(match record.get("acc_number").and_then(Value::as_text) {
            Some(number) if !number.is_empty() => Value::Text(Self::sanitize(number)),
            _ => Value::Null,
        })
    }
}
