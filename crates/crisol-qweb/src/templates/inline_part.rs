/// A piece of an inline template: text, or `{{ expression || default }}`.
#[derive(Debug, Clone, PartialEq)]
pub enum InlinePart {
    Literal(String),
    Expression {
        expression: Expression,
        default: String,
    },
}
use crisol_expression::Expression;
