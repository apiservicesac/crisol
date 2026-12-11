use super::DynamicDefault;
use crate::Value;

#[derive(Debug, Clone, PartialEq)]
pub enum FieldDefault {
    Value(Value),
    Dynamic(DynamicDefault),
}
