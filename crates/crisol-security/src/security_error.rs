use crisol_core::CrisolError;
use crisol_orm::OrmError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SecurityError {
    #[error(transparent)]
    Orm(#[from] OrmError),
    #[error("wrong login or password")]
    InvalidCredentials,
    #[error("not authenticated")]
    NotAuthenticated,
    #[error("password hashing failed: {0}")]
    Hashing(String),
    #[error("{0}")]
    InvalidPermission(String),
    #[error("too many attempts, try again in {} minutes", retry_after.as_secs().div_ceil(60).max(1))]
    TooManyAttempts { retry_after: std::time::Duration },
}

impl From<CrisolError> for SecurityError {
    fn from(error: CrisolError) -> Self {
        Self::Orm(OrmError::Core(error))
    }
}

impl From<sqlx::Error> for SecurityError {
    fn from(error: sqlx::Error) -> Self {
        Self::Orm(OrmError::Database(error))
    }
}

impl From<SecurityError> for OrmError {
    fn from(error: SecurityError) -> Self {
        match error {
            SecurityError::Orm(orm) => orm,
            hashing @ SecurityError::Hashing(_) => {
                Self::Core(CrisolError::Internal(hashing.to_string()))
            }
            other => Self::Core(CrisolError::Validation(other.to_string())),
        }
    }
}
