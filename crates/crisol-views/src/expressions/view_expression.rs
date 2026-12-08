use serde_json::{Value, json};

use crisol_expression::ComparisonOperator;

use crate::ViewLiteral;

/// A parsed `invisible`/`readonly`/`required`/`column_invisible` expression,
/// or the `context` dict of a button.
#[derive(Debug, Clone, PartialEq)]
pub enum ViewExpression {
    /// A field of the record, or a dotted path such as `parent.state`.
    Field(String),
    Literal(ViewLiteral),
    /// A Python list or tuple of literals.
    List(Vec<ViewLiteral>),
    /// A Python dict with text keys, such as a button's
    /// `context="{'password': password}"`.
    Dict(Vec<(String, ViewExpression)>),
    Not(Box<ViewExpression>),
    And(Box<ViewExpression>, Box<ViewExpression>),
    Or(Box<ViewExpression>, Box<ViewExpression>),
    Comparison {
        operator: ComparisonOperator,
        left: Box<ViewExpression>,
        right: Box<ViewExpression>,
    },
}

impl ViewExpression {
    /// The JSON AST evaluated by the web client.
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
