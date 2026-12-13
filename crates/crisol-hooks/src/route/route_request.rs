use std::collections::HashMap;

use serde_json::Value as Json;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RouteRequest {
    pub query: HashMap<String, String>,
    pub path_parameters: HashMap<String, String>,
    pub body: Json,
    pub cookies: HashMap<String, String>,
    pub client_address: Option<String>,
    pub client_platform: Option<String>,
    pub client_browser: Option<String>,
    pub user_id: Option<i64>,
    pub group_ids: Vec<i64>,
}

impl RouteRequest {
    pub fn path_integer(&self, name: &str) -> Option<i64> {
        self.path_parameters.get(name)?.parse().ok()
    }

    pub fn body_text(&self, key: &str) -> &str {
        self.body
            .get(key)
            .and_then(Json::as_str)
            .unwrap_or_default()
    }
}
