use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};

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
