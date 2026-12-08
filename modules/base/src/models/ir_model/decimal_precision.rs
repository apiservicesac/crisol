use crisol_macros::model;

/// `decimal.precision`: the number of decimals of a named usage ("Product
/// Price", "Discount"), which float and monetary fields name with
/// `digits = "<usage>"` (Odoo's `decimal.precision`). The modules that use
/// a precision ship its record.
#[model(
    name = "decimal.precision",
    description = "Decimal Precision",
    unique = "name"
)]
pub struct DecimalPrecision {
    pub id: i64,
    #[field(string = "Usage", required)]
    pub name: String,
    #[field(string = "Digits", required, default = 2)]
    pub digits: i64,
}
