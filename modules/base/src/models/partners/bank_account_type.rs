use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};

pub struct BankAccountType;

impl BankAccountType {
    pub const NORMAL: &'static str = "bank";
}

impl FieldComputer for BankAccountType {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        Ok(match record.get("acc_number").and_then(Value::as_text) {
            Some(number) if !number.trim().is_empty() => Value::from(Self::NORMAL),
            _ => Value::Null,
        })
    }
}
