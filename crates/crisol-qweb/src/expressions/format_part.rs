/// A piece of a format string: literal text or an expression to insert.
#[derive(Debug, Clone, PartialEq)]
pub enum FormatPart {
    Literal(String),
    Expression(Expression),
}
use crisol_expression::Expression;
