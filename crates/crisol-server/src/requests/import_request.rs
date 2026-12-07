use serde::Deserialize;
use serde_json::{Map, Value};

/// `POST /models/{model}/import`: one object of values per record to create.
#[derive(Debug, Deserialize)]
pub(crate) struct ImportRequest {
    pub rows: Vec<Map<String, Value>>,
}
