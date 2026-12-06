use chrono::{NaiveDate, TimeZone, Utc};
use crisol_core::typed::{FromFieldValue, Many2many, Many2one, One2many, TypedModel};
use crisol_core::{CrisolError, FieldValues, Value};
use crisol_macros::model;
use rust_decimal::Decimal;

#[model(name = "res.partner")]
pub struct Partner {
    pub name: String,
}

#[model(name = "account.move")]
pub struct Invoice {
    pub id: i64,
    pub name: String,
    pub reference: Option<String>,
    pub posted: bool,
    pub sequence: i64,
    pub rate: f64,
    pub amount: Decimal,
    pub invoice_date: Option<NaiveDate>,
    pub sent_at: Option<chrono::DateTime<Utc>>,
    pub payload: serde_json::Value,
    pub partner_id: Many2one<Partner>,
    pub reversed_id: Option<Many2one<Invoice>>,
    #[field(inverse = "reversed_id")]
    pub reversal_ids: One2many<Invoice>,
    #[field(
        relation = "move_partner_rel",
        column = "move_id",
        comodel_column = "partner_id"
    )]
    pub follower_ids: Many2many<Partner>,
}

fn complete_values() -> FieldValues {
    FieldValues::new()
        .with("id", 7)
        .with("name", "INV/001")
        .with("reference", Value::Null)
        .with("posted", Value::Null)
        .with("sequence", 3)
        .with("rate", Value::Float(0.18))
        .with("amount", Decimal::new(11800, 2))
        .with(
            "invoice_date",
            Value::Date(NaiveDate::from_ymd_opt(2026, 12, 5).unwrap()),
        )
        .with(
            "sent_at",
            Value::DateTime(Utc.with_ymd_and_hms(2026, 12, 5, 10, 30, 0).unwrap()),
        )
        .with("payload", Value::Json(serde_json::json!({"lines": 2})))
        .with("partner_id", 42)
        .with("reversed_id", Value::Null)
        .with("reversal_ids", Value::Ids(vec![8, 9]))
        .with("follower_ids", Value::Ids(vec![42]))
}

#[test]
fn from_values_converts_every_field() {
    let invoice = Invoice::from_values(&complete_values()).unwrap();
    assert_eq!(invoice.id, 7);
    assert_eq!(invoice.name, "INV/001");
    assert_eq!(invoice.reference, None);
    assert!(!invoice.posted, "null booleans read as false, like Odoo");
    assert_eq!(invoice.sequence, 3);
    assert_eq!(invoice.rate, 0.18);
    assert_eq!(invoice.amount, Decimal::new(11800, 2));
    assert_eq!(invoice.invoice_date, NaiveDate::from_ymd_opt(2026, 12, 5));
    assert_eq!(
        invoice.sent_at,
        Some(Utc.with_ymd_and_hms(2026, 12, 5, 10, 30, 0).unwrap())
    );
    assert_eq!(invoice.payload, serde_json::json!({"lines": 2}));
    assert_eq!(invoice.partner_id.id(), Some(42));
    assert_eq!(invoice.partner_id, Many2one::new(Some(42)));
    assert_eq!(invoice.reversed_id, None);
    assert_eq!(invoice.reversal_ids.ids(), [8, 9]);
    assert_eq!(invoice.follower_ids.ids(), [42]);
    assert_eq!(
        format!("{:?}", invoice.partner_id),
        "Many2one<res.partner>(Some(42))"
    );
}

#[test]
fn null_many2one_reads_as_no_id() {
    let values = complete_values().with("partner_id", Value::Null);
    let invoice = Invoice::from_values(&values).unwrap();
    assert_eq!(invoice.partner_id.id(), None);
    let present = complete_values().with("reversed_id", 3);
    let invoice = Invoice::from_values(&present).unwrap();
    assert_eq!(
        invoice.reversed_id.map(|reversed| reversed.id()),
        Some(Some(3))
    );
}

#[test]
fn null_in_a_required_type_names_the_field() {
    let values = complete_values().with("name", Value::Null);
    let error = Invoice::from_values(&values).err().unwrap();
    assert_eq!(
        error,
        CrisolError::Validation("`account.move.name`: expected text, found Null".to_owned())
    );
    let values = complete_values().with("amount", Value::Null);
    assert!(Invoice::from_values(&values).is_err());
}

#[test]
fn wrong_types_and_missing_fields_are_errors() {
    let values = complete_values().with("sequence", "three");
    let error = Invoice::from_values(&values).err().unwrap();
    assert!(
        error
            .to_string()
            .contains("`account.move.sequence`: expected an integer")
    );
    let mut values = complete_values();
    values.remove("payload");
    let error = Invoice::from_values(&values).err().unwrap();
    assert!(
        error
            .to_string()
            .contains("`account.move.payload` is missing")
    );
}

#[test]
fn scalar_conversions_follow_odoo_null_rules() {
    assert_eq!(bool::from_field_value(&Value::Null), Ok(false));
    assert!(i64::from_field_value(&Value::Null).is_err());
    assert!(f64::from_field_value(&Value::Null).is_err());
    assert!(Decimal::from_field_value(&Value::Null).is_err());
    assert!(String::from_field_value(&Value::Null).is_err());
    assert_eq!(Option::<i64>::from_field_value(&Value::Null), Ok(None));
    assert_eq!(
        Option::<i64>::from_field_value(&Value::Integer(4)),
        Ok(Some(4))
    );
    assert_eq!(
        Decimal::from_field_value(&Value::Integer(4)),
        Ok(Decimal::from(4))
    );
    assert_eq!(f64::from_field_value(&Value::Integer(4)), Ok(4.0));
    assert_eq!(
        serde_json::Value::from_field_value(&Value::Null),
        Ok(serde_json::Value::Null)
    );
    assert_eq!(
        One2many::<Partner>::from_field_value(&Value::Null).map(|lines| lines.ids().len()),
        Ok(0)
    );
}
