use crisol_core::CrisolError;
use crisol_orm::OrmError;

/// Why an email could not be sent, and whether trying again later may work
/// (a temporary SMTP reply or a connection problem) or not (the server
/// refused the message or the recipient).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MailDeliveryFailure {
    pub reason: String,
    pub temporary: bool,
}

impl MailDeliveryFailure {
    pub fn permanent(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
            temporary: false,
        }
    }

    pub fn temporary(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
            temporary: true,
        }
    }

    /// A failure to read the configuration: retrying does not help.
    pub fn from_error(error: OrmError) -> Self {
        Self::permanent(error.to_string())
    }

    /// The failure as a validation error shown to the user.
    pub fn into_error(self) -> OrmError {
        CrisolError::Validation(self.reason).into()
    }
}
