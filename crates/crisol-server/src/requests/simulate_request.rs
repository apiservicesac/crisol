use serde::Deserialize;

/// `POST /permissions/simulate`.
#[derive(Debug, Deserialize)]
pub(crate) struct SimulateRequest {
    pub user_id: i64,
    /// Models to summarize; every model when empty.
    #[serde(default)]
    pub models: Vec<String>,
}
