use crisol_expression::ExpressionLiteral;
use serde_json::{Number, Value};

/// A Python literal of a view expression.
#[derive(Debug, Clone, PartialEq)]
pub enum ViewLiteral {
    Text(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    /// Python `None`.
    Null,
}

impl ViewLiteral {
    pub fn to_json(&self) -> Value {
        match self {
            Self::Text(text) => Value::String(text.clone()),
            Self::Integer(integer) => Value::from(*integer),
            Self::Float(float) => Number::from_f64(*float).map_or(Value::Null, Value::Number),
            Self::Boolean(boolean) => Value::Bool(*boolean),
            Self::Null => Value::Null,
        }
    }
}

impl From<&ExpressionLiteral> for ViewLiteral {
    fn from(literal: &ExpressionLiteral) -> Self {
        match literal {
            ExpressionLiteral::None => Self::Null,
            ExpressionLiteral::Boolean(flag) => Self::Boolean(*flag),
            ExpressionLiteral::Integer(integer) => Self::Integer(*integer),
            ExpressionLiteral::Float(float) => Self::Float(*float),
            ExpressionLiteral::Text(text) => Self::Text(text.clone()),
        }
    }
}
