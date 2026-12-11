use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct SimulateRequest {
    pub user_id: i64,
    #[serde(default)]
    pub models: Vec<String>,
}
