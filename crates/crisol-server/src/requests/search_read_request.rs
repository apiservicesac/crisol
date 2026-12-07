use serde::Deserialize;

use super::RequestContext;

#[derive(Debug, Deserialize)]
pub(crate) struct SearchReadRequest {
    #[serde(default = "SearchReadRequest::empty_domain")]
    pub domain: serde_json::Value,
    #[serde(default)]
    pub fields: Vec<String>,
    pub order: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    /// Count the total up to this many records only (Odoo's `count_limit`).
    pub count_limit: Option<i64>,
    #[serde(default)]
    pub context: RequestContext,
}

impl SearchReadRequest {
    pub(crate) const MAX_LIMIT: i64 = 2000;

    fn empty_domain() -> serde_json::Value {
        serde_json::Value::Array(Vec::new())
    }
}
