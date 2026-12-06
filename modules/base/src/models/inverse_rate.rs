use crisol_core::{CrisolError, FieldComputer, FieldInverse, FieldValues, Value};
use rust_decimal::Decimal;

/// `inverse_company_rate = 1 / company_rate`, rounded like Odoo's rate
/// fields (12 decimals); writing it writes `company_rate = 1 / it`. Zero
/// counts as 1, as Odoo's `_compute_inverse_company_rate`.
pub struct InverseRate;

impl InverseRate {
    pub const DECIMALS: u32 = 12;

    /// `1 / value`, 1 for an empty or zero value.
    pub fn reciprocal(value: Option<&Value>) -> Value {
        let value = value
            .and_then(Value::as_decimal)
            .filter(|value| !value.is_zero())
            .unwrap_or(Decimal::ONE);
        Value::Decimal((Decimal::ONE / value).round_dp(Self::DECIMALS).normalize())
    }
}

impl FieldComputer for InverseRate {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        Ok(Self::reciprocal(record.get("company_rate")))
    }
}

impl FieldInverse for InverseRate {
    fn inverse(&self, values: &FieldValues) -> Result<FieldValues, CrisolError> {
        Ok(FieldValues::new().with(
            "company_rate",
            Self::reciprocal(values.get("inverse_company_rate")),
        ))
    }
}
