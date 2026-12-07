use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};

use crate::models::InverseRate;

/// A currency's `inverse_rate = 1 / rate` (Odoo's `_compute_current_rate`).
pub struct CurrencyInverseRate;

impl FieldComputer for CurrencyInverseRate {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        Ok(InverseRate::reciprocal(record.get("rate")))
    }
}
