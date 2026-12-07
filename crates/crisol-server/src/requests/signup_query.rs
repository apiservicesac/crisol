use serde::Deserialize;

/// `?token=` of a signup link.
#[derive(Debug, Deserialize)]
pub(crate) struct SignupQuery {
    pub token: String,
}
