use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use crisol_core::CrisolError;
use crisol_loader::{LoaderError, TranslationCatalog};
use crisol_orm::OrmError;
use crisol_security::SecurityError;
use serde_json::json;

/// An API failure, rendered as `{ "error": { "code", "message" } }`.
#[derive(Debug)]
pub struct ApiError {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: String,
}

impl ApiError {
    pub fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            code,
            message: message.into(),
        }
    }

    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, "bad_request", message)
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_FOUND, "not_found", message)
    }

    pub const VALIDATION: &'static str = "validation";
    pub const ACCESS_DENIED: &'static str = "access_denied";

    pub fn validation(message: impl Into<String>) -> Self {
        Self::new(StatusCode::UNPROCESSABLE_ENTITY, Self::VALIDATION, message)
    }

    /// A validation message a module declared as a code term, in the user's
    /// language; any other error is left as it is.
    pub fn localized(mut self, translations: &TranslationCatalog, language: &str) -> Self {
        if self.code == Self::VALIDATION {
            self.message = translations.message(&self.message, language);
        }
        self
    }

    pub fn payload_too_large(message: impl Into<String>) -> Self {
        Self::new(StatusCode::PAYLOAD_TOO_LARGE, "payload_too_large", message)
    }

    pub fn not_authenticated() -> Self {
        Self::new(
            StatusCode::UNAUTHORIZED,
            "not_authenticated",
            "Please log in",
        )
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, "internal", message)
    }

    /// A failure whose details (addresses, paths, definitions) stay in the
    /// server log: the client only learns that something went wrong.
    pub fn concealed(error: &dyn std::fmt::Display) -> Self {
        tracing::error!(%error, "request failed");
        Self::internal(Self::CONCEALED_MESSAGE)
    }

    pub const CONCEALED_MESSAGE: &'static str =
        "The server could not complete the request; the details are in its log";

    fn from_core(error: &CrisolError) -> Self {
        match error {
            CrisolError::UnknownModel(_) | CrisolError::UnknownMethod { .. } => {
                Self::not_found(error.to_string())
            }
            CrisolError::InvalidDomain(_) => Self::bad_request(error.to_string()),
            CrisolError::UnknownField { .. } => Self::validation(error.to_string()),
            CrisolError::Validation(message) => Self::validation(message.clone()),
            CrisolError::InvalidDefinition(_) | CrisolError::Manifest(_) => Self::concealed(error),
            CrisolError::ModuleDependency(_) => Self::internal(error.to_string()),
        }
    }

    fn from_database(error: &sqlx::Error) -> Self {
        let constraint = error
            .as_database_error()
            .and_then(|database| database.code())
            .map(|code| code.to_string());
        match constraint.as_deref() {
            Some("23505") => Self::validation("A record with the same unique value already exists"),
            Some("23503") => Self::validation("The record is still used by other records"),
            Some("23502") => Self::validation("A required value is missing"),
            _ => {
                tracing::error!(%error, "database error");
                Self::internal("Unexpected database error")
            }
        }
    }
}

impl From<OrmError> for ApiError {
    fn from(error: OrmError) -> Self {
        match &error {
            OrmError::Core(core) => Self::from_core(core),
            OrmError::Database(database) => Self::from_database(database),
            OrmError::Binding(_) => Self::validation(error.to_string()),
            OrmError::Attachment(_) | OrmError::Pdf(_) => Self::concealed(&error),
            OrmError::MissingRecords { .. } | OrmError::NoParentMethod { .. } => {
                Self::not_found(error.to_string())
            }
            OrmError::OperationDenied { .. }
            | OrmError::AccessDenied { .. }
            | OrmError::FieldAccessDenied { .. } => Self::new(
                StatusCode::FORBIDDEN,
                Self::ACCESS_DENIED,
                error.to_string(),
            ),
        }
    }
}

impl From<SecurityError> for ApiError {
    fn from(error: SecurityError) -> Self {
        match error {
            SecurityError::Orm(orm) => orm.into(),
            SecurityError::InvalidCredentials => Self::new(
                StatusCode::UNAUTHORIZED,
                "not_authenticated",
                error.to_string(),
            ),
            SecurityError::NotAuthenticated => Self::not_authenticated(),
            SecurityError::TooManyAttempts { .. } => Self::new(
                StatusCode::TOO_MANY_REQUESTS,
                "too_many_requests",
                error.to_string(),
            ),
            SecurityError::Hashing(_) | SecurityError::InvalidPermission(_) => {
                Self::validation(error.to_string())
            }
        }
    }
}

impl From<LoaderError> for ApiError {
    fn from(error: LoaderError) -> Self {
        match error {
            LoaderError::Orm(orm) => orm.into(),
            LoaderError::UnknownExternalIdentifier(_) => Self::not_found(error.to_string()),
            other => Self::concealed(&other),
        }
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        OrmError::Database(error).into()
    }
}

impl From<CrisolError> for ApiError {
    fn from(error: CrisolError) -> Self {
        Self::from_core(&error)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = json!({ "error": { "code": self.code, "message": self.message } });
        (self.status, Json(body)).into_response()
    }
}
