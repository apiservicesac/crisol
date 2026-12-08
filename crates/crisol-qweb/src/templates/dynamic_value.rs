use crate::FormatString;
use crisol_expression::Expression;

/// A value written as an expression (`t-att-x`, `t-value`, call arguments)
/// or as a format string (`t-attf-x`, `t-valuef`, `name.f` call arguments).
#[derive(Debug, Clone, PartialEq)]
pub enum DynamicValue {
    Expression(Expression),
    Format(FormatString),
}
