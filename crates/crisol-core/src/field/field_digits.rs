/// The decimals of a float or monetary field (Odoo's `digits=`): a fixed
/// precision and scale (`(16, 4)`), or the name of a `decimal.precision`
/// ("Product Price") whose digits the database keeps, with precision 16.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldDigits {
    Fixed { precision: u32, scale: u32 },
    Named(String),
}

impl FieldDigits {
    /// The precision of a named one, as Odoo's `get_digits`.
    pub const NAMED_PRECISION: u32 = 16;
    /// The decimals of a named precision without a record (`precision_get`).
    pub const DEFAULT_SCALE: u32 = 2;
}
