#[derive(Debug, Clone, PartialEq)]
pub enum InlinePart {
    Literal(String),
    Expression {
        expression: Expression,
        default: String,
    },
}
use crisol_expression::Expression;
