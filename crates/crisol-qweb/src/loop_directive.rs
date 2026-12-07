use crate::Expression;

/// `t-foreach="iterable" t-as="variable"`.
#[derive(Debug, Clone, PartialEq)]
pub struct LoopDirective {
    pub iterable: Expression,
    pub variable: String,
}
