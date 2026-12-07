use serde::Deserialize;

use super::RequestContext;

#[derive(Debug, Deserialize)]
pub(crate) struct NameSearchRequest {
    #[serde(default)]
    pub query: String,
    pub limit: Option<i64>,
    #[serde(default)]
    pub context: RequestContext,
}

impl NameSearchRequest {
    pub(crate) const DEFAULT_LIMIT: i64 = 8;
}
