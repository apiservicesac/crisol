use crisol_macros::model;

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
