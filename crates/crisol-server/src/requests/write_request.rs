use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct WriteRequest {
    pub ids: Vec<i64>,
    pub values: serde_json::Map<String, serde_json::Value>,
}
