use serde::Deserialize;

/// `?token=` of a signup link.
#[derive(Debug, Deserialize)]
pub struct SignupQuery {
    pub token: String,
}
