#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckConstraint {
    pub name: String,
    pub expression: String,
    pub message: String,
}

impl CheckConstraint {
    pub fn new(name: &str, expression: &str, message: &str) -> Self {
        Self {
            name: name.to_owned(),
            expression: expression.to_owned(),
            message: message.to_owned(),
        }
    }
}
