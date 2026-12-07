use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct CreateRequest {
    pub values: serde_json::Map<String, serde_json::Value>,
}
