use serde::Deserialize;

use super::RequestContext;

#[derive(Debug, Deserialize)]
pub struct NameSearchRequest {
    #[serde(default)]
    pub query: String,
    pub limit: Option<i64>,
    #[serde(default)]
    pub context: RequestContext,
}

impl NameSearchRequest {
    pub const DEFAULT_LIMIT: i64 = 8;
}
