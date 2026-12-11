use crisol_core::{CrisolError, Value};
use crisol_transport::TransportError;
use thiserror::Error;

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

impl OrmError {
    pub(crate) fn unsupported_value(model: &str, field: &str, value: &Value) -> Self {
        CrisolError::Validation(format!("`{model}.{field}` cannot be set from {value:?}")).into()
    }
}

impl From<TransportError> for OrmError {
    fn from(error: TransportError) -> Self {
        match error {
            TransportError::Refused(term) => CrisolError::UserError(term.source.to_owned()).into(),
            TransportError::Image(reason) => Self::Attachment(reason),
            TransportError::Pdf(reason) => Self::Pdf(reason),
        }
    }
}
