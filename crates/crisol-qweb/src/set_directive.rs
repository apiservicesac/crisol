use crate::DynamicValue;

/// `t-set`: a variable from `t-value`, `t-valuef` or, without them, the
/// element's rendered content (as Markup).
#[derive(Debug, Clone, PartialEq)]
pub struct SetDirective {
    pub variable: String,
    pub value: Option<DynamicValue>,
}
