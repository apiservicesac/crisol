use serde::Deserialize;

/// `POST /models/{model}/onchange`: the values of a form and the field the
/// user just changed; no field for a new record.
#[derive(Debug, Deserialize)]
pub(crate) struct OnchangeRequest {
    pub values: serde_json::Map<String, serde_json::Value>,
    #[serde(default)]
    pub field: Option<String>,
}
