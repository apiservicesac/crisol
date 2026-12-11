use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct OnchangeRequest {
    pub values: serde_json::Map<String, serde_json::Value>,
    #[serde(default)]
    pub field: Option<String>,
}
