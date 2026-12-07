/// A token of a QWeb (Python) expression.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ExpressionToken {
    /// A name or a keyword (`and`, `not`, `lambda`, `True`…).
    Name(String),
    Integer(i64),
    Float(f64),
    Text(String),
    /// An operator or a punctuation mark.
    Symbol(&'static str),
}
