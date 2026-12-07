use thiserror::Error;

/// Errors raised while defining or validating models, domains and modules.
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
    #[error("validation failed: {0}")]
    Validation(String),
    #[error("module dependency error: {0}")]
    ModuleDependency(String),
    #[error("invalid manifest: {0}")]
    Manifest(String),
}
