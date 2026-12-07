use crisol_core::{CrisolError, FieldComputer, FieldInverse, FieldValues, Value};

/// A value that lives only in a form and is never stored, as Odoo's
/// `fields.Char(store=False)` (the password of the identity check): it reads
/// empty and writing it keeps nothing. Buttons pass it to their method in
/// their `context`.
pub struct FormOnlyValue;

impl FieldComputer for FormOnlyValue {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let _ = record;
        Ok(Value::Null)
    }
}

impl FieldInverse for FormOnlyValue {
    fn inverse(&self, values: &FieldValues) -> Result<FieldValues, CrisolError> {
        let _ = values;
        Ok(FieldValues::new())
    }
}
