use crisol_core::CodeTerm;

/// Why a file could not be processed: the user gave something Crisol
/// refuses (`Refused`, a message to translate and show), or an image or a
/// PDF could not be read or written.
#[derive(Debug, thiserror::Error)]
pub enum TransportError {
    #[error("{}", .0.source)]
    Refused(CodeTerm),
    #[error("{0}")]
    Image(String),
    #[error("{0}")]
    Pdf(String),
}
