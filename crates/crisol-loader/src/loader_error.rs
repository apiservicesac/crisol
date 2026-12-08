use crisol_core::CrisolError;
use crisol_orm::OrmError;
use crisol_views::ViewError;
use thiserror::Error;

/// Errors while reading, installing or resolving modules and their data.
#[derive(Debug, Error)]
pub enum LoaderError {
    #[error(transparent)]
    Orm(#[from] OrmError),
    #[error(transparent)]
    View(#[from] ViewError),
    #[error("cannot read `{path}`: {reason}")]
    File { path: String, reason: String },
    #[error("invalid manifest `{path}`: {reason}")]
    Manifest { path: String, reason: String },
    #[error("unknown language `{0}`")]
    UnknownLanguage(String),
    #[error("unknown external identifier `{0}`")]
    UnknownExternalIdentifier(String),
    #[error("{path}:{line}: {reason}")]
    Translation {
        path: String,
        line: usize,
        reason: String,
    },
    #[error("{file}: record `{xml_id}`: {reason}")]
    Data {
        file: String,
        xml_id: String,
        reason: String,
    },
}

impl From<CrisolError> for LoaderError {
    fn from(error: CrisolError) -> Self {
        Self::Orm(OrmError::Core(error))
    }
}

impl From<sqlx::Error> for LoaderError {
    fn from(error: sqlx::Error) -> Self {
        Self::Orm(OrmError::Database(error))
    }
}

impl From<LoaderError> for OrmError {
    /// An unknown external identifier is missing; any other failure of the
    /// files a module ships is the server's own.
    fn from(error: LoaderError) -> Self {
        match error {
            LoaderError::Orm(orm) => orm,
            LoaderError::UnknownExternalIdentifier(_) => {
                Self::Core(CrisolError::Missing(error.to_string()))
            }
            other => Self::Core(CrisolError::Internal(other.to_string())),
        }
    }
}
