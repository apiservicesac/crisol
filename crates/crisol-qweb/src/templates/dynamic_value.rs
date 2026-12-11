use crate::FormatString;
use crisol_expression::Expression;

#[derive(Debug, Clone, PartialEq)]
pub enum DynamicValue {
    Expression(Expression),
    Format(FormatString),
}
