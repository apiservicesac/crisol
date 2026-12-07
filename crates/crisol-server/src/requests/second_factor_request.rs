use serde::Deserialize;

/// `POST /session/mfa`: the code of the second factor, and whether to
/// trust this browser from now on.
#[derive(Debug, Deserialize)]
pub(crate) struct SecondFactorRequest {
    pub code: String,
    #[serde(default)]
    pub remember: bool,
}
