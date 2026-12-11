use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};
use rust_decimal::Decimal;

/// Order total: untaxed amount plus 18% tax.
pub(crate) struct OrderTotal;

impl FieldComputer for OrderTotal {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let untaxed = record
            .get("amount_untaxed")
            .and_then(Value::as_decimal)
            .unwrap_or_default();
        Ok(Value::Decimal((untaxed * Decimal::new(118, 2)).round_dp(2)))
    }
}
