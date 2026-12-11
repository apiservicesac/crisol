use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ExpressionError {
    #[error("invalid expression `{expression}`: {reason}")]
    Syntax { expression: String, reason: String },
}

impl ExpressionError {
    pub fn syntax(expression: &str, reason: &str) -> Self {
        Self::Syntax {
            expression: expression.to_owned(),
            reason: reason.to_owned(),
        }
    }
}
