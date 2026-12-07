use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct LoginRequest {
    pub login: String,
    pub password: String,
}
