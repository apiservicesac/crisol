use serde::Deserialize;

/// The login page's Reset Password form: a login or an email.
#[derive(Debug, Deserialize)]
pub struct ResetPasswordRequest {
    pub login: String,
}
