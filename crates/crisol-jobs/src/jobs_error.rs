use crisol_core::CrisolError;
use crisol_orm::OrmError;
use crisol_security::SecurityError;
use thiserror::Error;

/// Errors of the job queue, the workers and the scheduler.
#[derive(Debug, Error)]
pub enum JobsError {
    #[error(transparent)]
    Orm(#[from] OrmError),
    #[error(transparent)]
    Security(#[from] SecurityError),
    #[error("no job handler is named `{0}`")]
    UnknownHandler(String),
    #[error("unknown interval unit `{0}`")]
    UnknownIntervalUnit(String),
    /// A failure of the queue itself, logged, never shown.
    #[error("{0}")]
    Internal(String),
}

impl From<CrisolError> for JobsError {
    fn from(error: CrisolError) -> Self {
        Self::Orm(OrmError::Core(error))
    }
}

impl From<sqlx::Error> for JobsError {
    fn from(error: sqlx::Error) -> Self {
        Self::Orm(OrmError::Database(error))
    }
}

impl From<JobsError> for OrmError {
    fn from(error: JobsError) -> Self {
        match error {
            JobsError::Orm(orm) => orm,
            JobsError::Security(security) => security.into(),
            other => Self::Core(CrisolError::Internal(other.to_string())),
        }
    }
}

impl JobsError {
    /// Whether PostgreSQL answered the given SQLSTATE (`40001`, `55P03`).
    pub(crate) fn has_code(&self, code: &str) -> bool {
        match self {
            Self::Orm(OrmError::Database(sqlx::Error::Database(error))) => {
                error.code().as_deref() == Some(code)
            }
            _ => false,
        }
    }
}
