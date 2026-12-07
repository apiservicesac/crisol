use crate::ComparisonOperator;

/// A lexical token of a view expression. Keywords (`and`, `or`, `not`, `in`,
/// `True`, `False`, `None`) arrive as identifiers.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ExpressionToken {
    Identifier(String),
    Text(String),
    Integer(i64),
    Float(f64),
    Comparison(ComparisonOperator),
    LeftParenthesis,
    RightParenthesis,
    LeftBracket,
    RightBracket,
    LeftBrace,
    RightBrace,
    Colon,
    Comma,
    Minus,
}
