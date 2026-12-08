use crisol_core::CrisolError;
use crisol_transport::TransportError;
use thiserror::Error;

/// Errors of the ORM: definition problems, validation, access and database failures.
#[derive(Debug, Error)]
pub enum OrmError {
    #[error(transparent)]
    Core(#[from] CrisolError),
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("cannot bind value: {0}")]
    Binding(String),
    #[error("records not found in `{model}`: {ids:?}")]
    MissingRecords { model: String, ids: Vec<i64> },
    #[error("you may not {operation} `{model}` records")]
    OperationDenied { model: String, operation: String },
    #[error("access denied ({operation}) to `{model}` records {ids:?}")]
    AccessDenied {
        model: String,
        operation: String,
        ids: Vec<i64>,
    },
    #[error("you may not access the field `{field}` of `{model}`")]
    FieldAccessDenied { model: String, field: String },
    #[error("attachment store error: {0}")]
    Attachment(String),
    #[error("PDF engine error: {0}")]
    Pdf(String),
    #[error("`{model}.{method}` has no parent implementation to call")]
    NoParentMethod { model: String, method: String },
}

impl From<TransportError> for OrmError {
    /// A refused file is refused to the user, in English: callers with an
    /// environment translate it with `Environment::user_error`. A file that
    /// cannot be read or written fails like the attachment store or the
    /// PDF engine.
    fn from(error: TransportError) -> Self {
        match error {
            TransportError::Refused(term) => CrisolError::UserError(term.source.to_owned()).into(),
            TransportError::Image(reason) => Self::Attachment(reason),
            TransportError::Pdf(reason) => Self::Pdf(reason),
        }
    }
}
