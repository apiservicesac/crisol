use crisol_core::CrisolError;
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

impl OrmError {
    /// Whether the error is an access refusal of any kind.
    pub fn is_access_error(&self) -> bool {
        matches!(
            self,
            OrmError::OperationDenied { .. }
                | OrmError::AccessDenied { .. }
                | OrmError::FieldAccessDenied { .. }
        )
    }
}
