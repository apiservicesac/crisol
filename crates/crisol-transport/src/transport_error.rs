use crisol_core::CodeTerm;

#[derive(Debug, thiserror::Error)]
pub enum TransportError {
    #[error("{}", .0.source)]
    Refused(CodeTerm),
    #[error("{0}")]
    Image(String),
    #[error("{0}")]
    Pdf(String),
}
