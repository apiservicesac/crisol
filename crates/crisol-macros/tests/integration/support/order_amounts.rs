use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};
use rust_decimal::Decimal;

/// Line subtotal: quantity times unit price.
pub(super) struct LineSubtotal;

impl FieldComputer for LineSubtotal {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let quantity = record.get("quantity").and_then(Value::as_decimal);
        let price = record.get("price_unit").and_then(Value::as_decimal);
        Ok(Value::Decimal(
            quantity.unwrap_or_default() * price.unwrap_or_default(),
        ))
    }
}

/// Order total: untaxed amount plus 18% tax.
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
