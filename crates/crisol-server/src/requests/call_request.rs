use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct CallRequest {
    #[serde(default)]
    pub ids: Vec<i64>,
    #[serde(default)]
    pub arguments: serde_json::Value,
}
