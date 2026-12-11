#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ExpressionToken {
    Name(String),
    Integer(i64),
    Float(f64),
    Text(String),
    Symbol(&'static str),
}
