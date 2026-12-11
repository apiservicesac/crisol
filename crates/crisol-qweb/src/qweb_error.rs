use crisol_expression::ExpressionError;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Error)]
pub enum QwebError {
    #[error(transparent)]
    Syntax(#[from] ExpressionError),
    #[error("template `{template}`: {reason}")]
    Template { template: String, reason: String },
    #[error("{0}")]
    Evaluation(String),
    #[error("template `{0}` does not exist")]
    UnknownTemplate(String),
    #[error("{0}")]
    Context(String),
    #[error("template `{template}`, {location}: {source}")]
    Rendering {
        template: String,
        location: String,
        #[source]
        source: Box<Self>,
    },
}

impl QwebError {
    pub(crate) fn evaluation(reason: impl Into<String>) -> Self {
        Self::Evaluation(reason.into())
    }

    pub fn located(self, template: &str, location: &str) -> Self {
        match self {
            Self::Rendering { .. } => self,
            other => Self::Rendering {
                template: template.to_owned(),
                location: location.to_owned(),
                source: Box::new(other),
            },
        }
    }
}
