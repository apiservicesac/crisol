use serde_json::Value as Json;

#[derive(Debug, Clone, PartialEq)]
pub struct BusRecord {
    pub id: i64,
    pub channel: String,
    pub message: Json,
}
