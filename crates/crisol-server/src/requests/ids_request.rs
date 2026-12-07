use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct IdsRequest {
    pub ids: Vec<i64>,
}
