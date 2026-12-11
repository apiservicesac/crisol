use crisol_core::CrisolError;
use crisol_orm::OrmError;
use crisol_security::SecurityError;
use thiserror::Error;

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
    pub(crate) fn has_code(&self, code: &str) -> bool {
        match self {
            Self::Orm(OrmError::Database(sqlx::Error::Database(error))) => {
                error.code().as_deref() == Some(code)
            }
            _ => false,
        }
    }
}
