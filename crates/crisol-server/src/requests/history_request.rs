use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct HistoryRequest {
    pub id: i64,
}
