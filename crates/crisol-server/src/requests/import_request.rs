use serde::Deserialize;
use serde_json::{Map, Value};

#[derive(Debug, Deserialize)]
pub(crate) struct ImportRequest {
    pub rows: Vec<Map<String, Value>>,
}
