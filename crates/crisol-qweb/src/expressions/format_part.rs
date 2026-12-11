#[derive(Debug, Clone, PartialEq)]
pub enum FormatPart {
    Literal(String),
    Expression(Expression),
}
use crisol_expression::Expression;
