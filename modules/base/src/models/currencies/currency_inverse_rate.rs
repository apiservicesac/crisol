use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};

use crate::models::InverseRate;

pub struct CurrencyInverseRate;

impl FieldComputer for CurrencyInverseRate {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        Ok(InverseRate::reciprocal(record.get("rate")))
    }
}
