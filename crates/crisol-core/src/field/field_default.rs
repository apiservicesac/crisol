use super::DynamicDefault;
use crate::Value;

/// What a new record gets when the field is not given: a constant (Odoo's
/// `default=`) or a value taken from the request (`DynamicDefault`).
#[derive(Debug, Clone, PartialEq)]
pub enum FieldDefault {
    Value(Value),
    Dynamic(DynamicDefault),
}
