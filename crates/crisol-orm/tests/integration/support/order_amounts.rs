use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};
use rust_decimal::Decimal;

/// Test computers: line subtotal and order total.
pub(super) struct LineSubtotal;

impl FieldComputer for LineSubtotal {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let quantity = record
            .get("quantity")
            .and_then(Value::as_decimal)
            .unwrap_or_default();
        let price = record
            .get("price_unit")
            .and_then(Value::as_decimal)
            .unwrap_or_default();
        Ok(Value::Decimal(quantity * price))
    }
}

pub(super) struct OrderTotal;

impl FieldComputer for OrderTotal {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let untaxed = record
            .get("amount_untaxed")
            .and_then(Value::as_decimal)
            .unwrap_or_default();
        Ok(Value::Decimal((untaxed * Decimal::new(118, 2)).round_dp(2)))
    }
}
