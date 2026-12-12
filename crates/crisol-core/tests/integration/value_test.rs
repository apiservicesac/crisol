use crisol_core::Value;
use rust_decimal::Decimal;

#[test]
fn values_of_one_kind_add_up_exactly() {
    let decimal = |text: &str| Value::Decimal(text.parse().unwrap());
    assert_eq!(
        decimal("0.1").checked_add(&decimal("0.2")),
        Some(decimal("0.3"))
    );
    assert_eq!(
        Value::Integer(2).checked_add(&Value::Integer(3)),
        Some(Value::Integer(5))
    );
    assert_eq!(
        Value::Integer(i64::MAX).checked_add(&Value::Integer(1)),
        None
    );
    assert_eq!(
        Value::Decimal(Decimal::MAX).checked_add(&decimal("1")),
        None
    );
    assert_eq!(Value::from("1").checked_add(&Value::Integer(1)), None);
}
