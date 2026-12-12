use thiserror::Error;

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
    #[error("invalid order: {0}")]
    InvalidOrder(String),
    #[error("invalid grouping: {0}")]
    InvalidGroupBy(String),
    #[error("invalid model definition: {0}")]
    InvalidDefinition(String),
    #[error("validation failed: {0}")]
    Validation(String),
    #[error("{0}")]
    UserError(String),
    #[error("not found: {0}")]
    Missing(String),
    #[error("internal error: {0}")]
    Internal(String),
    #[error("module dependency error: {0}")]
    ModuleDependency(String),
    #[error("invalid manifest: {0}")]
    Manifest(String),
}
