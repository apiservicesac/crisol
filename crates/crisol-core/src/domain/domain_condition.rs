use super::DomainOperator;
use crate::FieldPath;

#[derive(Debug, Clone, PartialEq)]
pub struct DomainCondition {
    pub path: FieldPath,
    pub operator: DomainOperator,
    pub value: serde_json::Value,
}

impl DomainCondition {
    pub fn new(path: &str, operator: DomainOperator, value: serde_json::Value) -> Self {
        Self {
            path: FieldPath::new(path),
            operator,
            value,
        }
    }
}
