use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct CreateRequest {
    pub values: serde_json::Map<String, serde_json::Value>,
    #[serde(default)]
    pub fields: Vec<String>,
}
