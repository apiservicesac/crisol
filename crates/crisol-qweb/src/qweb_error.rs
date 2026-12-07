use thiserror::Error;

/// Every error of parsing, compiling and rendering QWeb templates and
/// expressions.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum QwebError {
    #[error("invalid expression `{expression}`: {reason}")]
    Syntax { expression: String, reason: String },
    #[error("template `{template}`: {reason}")]
    Template { template: String, reason: String },
    #[error("{0}")]
    Evaluation(String),
    #[error("template `{0}` does not exist")]
    UnknownTemplate(String),
    /// Raised by the `QwebContext` (reading records, formatting fields).
    #[error("{0}")]
    Context(String),
    #[error("template `{template}`, {location}: {source}")]
    Rendering {
        template: String,
        location: String,
        #[source]
        source: Box<QwebError>,
    },
}

impl QwebError {
    pub fn evaluation(reason: impl Into<String>) -> Self {
        Self::Evaluation(reason.into())
    }

    /// Adds where the error happened, once: the innermost location wins.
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
