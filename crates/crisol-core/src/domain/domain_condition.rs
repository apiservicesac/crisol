use super::DomainOperator;

#[derive(Debug, Clone, PartialEq)]
pub struct DomainCondition {
    pub path: Vec<String>,
    pub operator: DomainOperator,
    pub value: serde_json::Value,
}

impl DomainCondition {
    pub fn new(path: &str, operator: DomainOperator, value: serde_json::Value) -> Self {
        Self {
            path: path.split('.').map(str::to_owned).collect(),
            operator,
            value,
        }
    }
}
