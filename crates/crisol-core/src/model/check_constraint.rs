use crate::CodeTerm;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckConstraint {
    pub name: String,
    pub expression: String,
    pub message: CodeTerm,
}

impl CheckConstraint {
    pub fn new(name: &str, expression: &str, message: CodeTerm) -> Self {
        Self {
            name: name.to_owned(),
            expression: expression.to_owned(),
            message,
        }
    }
}
