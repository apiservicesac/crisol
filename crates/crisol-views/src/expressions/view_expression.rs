use serde_json::{Value, json};

use crisol_expression::ComparisonOperator;

use crate::ViewLiteral;

#[derive(Debug, Clone, PartialEq)]
pub enum ViewExpression {
    Field(String),
    Literal(ViewLiteral),
    List(Vec<ViewLiteral>),
    Dict(Vec<(String, Self)>),
    Not(Box<Self>),
    And(Box<Self>, Box<Self>),
    Or(Box<Self>, Box<Self>),
    Comparison {
        operator: ComparisonOperator,
        left: Box<Self>,
        right: Box<Self>,
    },
}

impl ViewExpression {
    pub fn to_json(&self) -> Value {
        match self {
            Self::Field(name) => json!({ "field": name }),
            Self::Literal(literal) => json!({ "value": literal.to_json() }),
            Self::List(items) => {
                json!({ "list": items.iter().map(ViewLiteral::to_json).collect::<Vec<_>>() })
            }
            Self::Dict(entries) => {
                let entries: serde_json::Map<String, Value> = entries
                    .iter()
                    .map(|(key, value)| (key.clone(), value.to_json()))
                    .collect();
                json!({ "dict": entries })
            }
            Self::Not(operand) => json!({ "op": "not", "operand": operand.to_json() }),
            Self::And(left, right) => {
                json!({ "op": "and", "left": left.to_json(), "right": right.to_json() })
            }
            Self::Or(left, right) => {
                json!({ "op": "or", "left": left.to_json(), "right": right.to_json() })
            }
            Self::Comparison {
                operator,
                left,
                right,
            } => {
                json!({ "op": operator.symbol(), "left": left.to_json(), "right": right.to_json() })
            }
        }
    }
}
