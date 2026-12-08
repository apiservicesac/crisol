use std::collections::HashMap;

use serde_json::Value as Json;

/// What a module route receives: the query, the JSON body, the cookies
/// and the client, and for `RouteAccess::PendingSession` the user whose
/// session waits for its second factor.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RouteRequest {
    pub query: HashMap<String, String>,
    pub body: Json,
    pub cookies: HashMap<String, String>,
    pub client_address: Option<String>,
    pub client_platform: Option<String>,
    pub client_browser: Option<String>,
    pub user_id: Option<i64>,
}

impl RouteRequest {
    /// A text of the body, empty when missing.
    pub fn body_text(&self, key: &str) -> &str {
        self.body
            .get(key)
            .and_then(Json::as_str)
            .unwrap_or_default()
    }
}
