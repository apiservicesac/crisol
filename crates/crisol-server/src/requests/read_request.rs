use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct ReadRequest {
    pub ids: Vec<i64>,
    #[serde(default)]
    pub fields: Vec<String>,
}
