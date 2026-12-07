use serde::Deserialize;

/// The signup page's form: the token of the link and the new password.
#[derive(Debug, Deserialize)]
pub(crate) struct SignupRequest {
    pub token: String,
    pub password: String,
}
