use serde_json::{Value as Json, json};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportRowError {
    pub row: usize,
    pub field: Option<String>,
    pub message: String,
}

impl ImportRowError {
    pub fn to_json(&self) -> Json {
        json!({ "row": self.row, "field": self.field, "message": self.message })
    }
}
