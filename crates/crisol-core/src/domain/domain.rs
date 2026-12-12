use chrono::{DateTime, Utc};

use super::DomainCondition;
use crate::Value;

#[derive(Debug, Clone, PartialEq)]
pub enum Domain {
    True,
    False,
    And(Vec<Self>),
    Or(Vec<Self>),
    Not(Box<Self>),
    Condition(DomainCondition),
}

impl Domain {
    pub fn all() -> Self {
        Self::True
    }

    pub fn condition(
        path: &str,
        operator: super::DomainOperator,
        value: serde_json::Value,
    ) -> Self {
        Self::Condition(DomainCondition::new(path, operator, value))
    }

    pub fn equal(path: &str, value: serde_json::Value) -> Self {
        Self::condition(path, super::DomainOperator::Equal, value)
    }

    pub fn is_in(path: &str, values: serde_json::Value) -> Self {
        Self::condition(path, super::DomainOperator::In, values)
    }

    pub fn later_than(path: &str, moment: DateTime<Utc>) -> Self {
        Self::moment(path, super::DomainOperator::Greater, moment)
    }

    pub fn since(path: &str, moment: DateTime<Utc>) -> Self {
        Self::moment(path, super::DomainOperator::GreaterOrEqual, moment)
    }

    pub fn until(path: &str, moment: DateTime<Utc>) -> Self {
        Self::moment(path, super::DomainOperator::LessOrEqual, moment)
    }

    fn moment(path: &str, operator: super::DomainOperator, moment: DateTime<Utc>) -> Self {
        Self::condition(path, operator, Value::DateTime(moment).to_json())
    }

    pub fn or(self, other: Self) -> Self {
        match (self, other) {
            (Self::False, domain) | (domain, Self::False) => domain,
            (Self::Or(mut left), domain) => {
                left.push(domain);
                Self::Or(left)
            }
            (left, right) => Self::Or(vec![left, right]),
        }
    }

    pub fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::True, domain) | (domain, Self::True) => domain,
            (Self::And(mut left), Self::And(right)) => {
                left.extend(right);
                Self::And(left)
            }
            (Self::And(mut left), domain) => {
                left.push(domain);
                Self::And(left)
            }
            (left, right) => Self::And(vec![left, right]),
        }
    }

    pub fn to_json(&self) -> serde_json::Value {
        let mut items = Vec::new();
        self.push_json(&mut items);
        serde_json::Value::Array(items)
    }

    fn push_json(&self, items: &mut Vec<serde_json::Value>) {
        match self {
            Self::True => items.push(serde_json::json!([1, "=", 1])),
            Self::False => items.push(serde_json::json!([0, "=", 1])),
            Self::And(terms) | Self::Or(terms) => {
                let symbol = if matches!(self, Self::And(_)) {
                    "&"
                } else {
                    "|"
                };
                if terms.is_empty() {
                    let neutral = if matches!(self, Self::And(_)) {
                        Self::True
                    } else {
                        Self::False
                    };
                    return neutral.push_json(items);
                }
                for _ in 1..terms.len() {
                    items.push(serde_json::Value::from(symbol));
                }
                for term in terms {
                    term.push_json(items);
                }
            }
            Self::Not(term) => {
                items.push(serde_json::Value::from("!"));
                term.push_json(items);
            }
            Self::Condition(condition) => items.push(serde_json::json!([
                condition.path.as_str(),
                condition.operator.symbol(),
                condition.value
            ])),
        }
    }

    pub fn mentions(&self, field_name: &str) -> bool {
        match self {
            Self::True | Self::False => false,
            Self::And(terms) | Self::Or(terms) => {
                terms.iter().any(|term| term.mentions(field_name))
            }
            Self::Not(term) => term.mentions(field_name),
            Self::Condition(condition) => condition.path.first() == field_name,
        }
    }
}
