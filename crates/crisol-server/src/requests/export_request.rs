use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct ExportRequest {
    pub ids: Vec<i64>,
    pub fields: Vec<String>,
}
