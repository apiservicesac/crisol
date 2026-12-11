use crate::DynamicValue;

#[derive(Debug, Clone, PartialEq)]
pub struct SetDirective {
    pub variable: String,
    pub value: Option<DynamicValue>,
}
