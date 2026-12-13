use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct CopyRequest {
    pub ids: Vec<i64>,
    #[serde(default)]
    pub default: serde_json::Map<String, serde_json::Value>,
}
