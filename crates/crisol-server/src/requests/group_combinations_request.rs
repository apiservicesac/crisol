use serde::Deserialize;

use super::RequestContext;

#[derive(Debug, Deserialize)]
pub(crate) struct GroupCombinationsRequest {
    #[serde(default = "GroupCombinationsRequest::empty_domain")]
    pub domain: serde_json::Value,
    #[serde(default)]
    pub groupby: Vec<String>,
    #[serde(default)]
    pub aggregates: Vec<String>,
    #[serde(default)]
    pub context: RequestContext,
}

impl GroupCombinationsRequest {
    fn empty_domain() -> serde_json::Value {
        serde_json::Value::Array(Vec::new())
    }
}
