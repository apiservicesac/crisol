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
    #[error("{0}")]
    Validation(String),
}

impl From<CrisolError> for JobsError {
    fn from(error: CrisolError) -> Self {
        JobsError::Orm(OrmError::Core(error))
    }
}

impl From<sqlx::Error> for JobsError {
    fn from(error: sqlx::Error) -> Self {
        JobsError::Orm(OrmError::Database(error))
    }
}

impl From<JobsError> for OrmError {
    fn from(error: JobsError) -> Self {
        match error {
            JobsError::Orm(orm) => orm,
            JobsError::Security(security) => security.into(),
            other => OrmError::Core(CrisolError::Validation(other.to_string())),
        }
    }
}

impl JobsError {
    /// Whether PostgreSQL answered the given SQLSTATE (`40001`, `55P03`).
    pub fn has_code(&self, code: &str) -> bool {
        match self {
            JobsError::Orm(OrmError::Database(sqlx::Error::Database(error))) => {
                error.code().as_deref() == Some(code)
            }
            _ => false,
        }
    }
}
