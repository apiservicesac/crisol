use thiserror::Error;

/// Errors raised while defining or validating models, domains and
/// modules, and the kinds of failure every crate reports through the ORM.
#[derive(Debug, Error, Clone, PartialEq)]
pub enum CrisolError {
    #[error("unknown model `{0}`")]
    UnknownModel(String),
    #[error("unknown field `{field}` on model `{model}`")]
    UnknownField { model: String, field: String },
    #[error("unknown method `{method}` on model `{model}`")]
    UnknownMethod { model: String, method: String },
    #[error("invalid domain: {0}")]
    InvalidDomain(String),
    #[error("invalid model definition: {0}")]
    InvalidDefinition(String),
    /// A value that does not fit its field (a missing required value, an
    /// option that does not exist), worded for developers.
    #[error("validation failed: {0}")]
    Validation(String),
    /// A refusal for the user, already in their language (Odoo's
    /// `UserError` and `ValidationError`), see `UserMessage`.
    #[error("{0}")]
    UserError(String),
    /// A record or a resource that does not exist (Odoo's `MissingError`).
    #[error("not found: {0}")]
    Missing(String),
    /// A failure of the server itself (a key, a hash, a missing service):
    /// logged, never shown to the user.
    #[error("internal error: {0}")]
    Internal(String),
    #[error("module dependency error: {0}")]
    ModuleDependency(String),
    #[error("invalid manifest: {0}")]
    Manifest(String),
}
