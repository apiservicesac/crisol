use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};

/// Line subtotal: quantity times unit price.
pub struct LineSubtotal;

impl FieldComputer for LineSubtotal {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let quantity = record.get("quantity").and_then(Value::as_decimal);
        let price = record.get("price_unit").and_then(Value::as_decimal);
        Ok(Value::Decimal(
            quantity.unwrap_or_default() * price.unwrap_or_default(),
        ))
    }
}
