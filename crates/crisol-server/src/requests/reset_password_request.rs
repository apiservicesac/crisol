use serde::Deserialize;

/// The login page's Reset Password form: a login or an email.
#[derive(Debug, Deserialize)]
pub(crate) struct ResetPasswordRequest {
    pub login: String,
}
