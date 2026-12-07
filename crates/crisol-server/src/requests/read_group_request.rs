use serde::Deserialize;

use super::RequestContext;

#[derive(Debug, Deserialize)]
pub(crate) struct ReadGroupRequest {
    #[serde(default = "ReadGroupRequest::empty_domain")]
    pub domain: serde_json::Value,
    pub groupby: String,
    #[serde(default)]
    pub aggregates: Vec<String>,
    #[serde(default)]
    pub context: RequestContext,
}

impl ReadGroupRequest {
    fn empty_domain() -> serde_json::Value {
        serde_json::Value::Array(Vec::new())
    }
}
