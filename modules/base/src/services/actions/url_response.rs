use serde_json::{Value as Json, json};

use super::UrlTarget;
use crate::models::UrlAction;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UrlResponse {
    pub url: String,
    pub target: UrlTarget,
}

impl UrlResponse {
    pub const TYPE: &'static str = UrlAction::NAME;

    pub fn new(url: &str, target: UrlTarget) -> Self {
        Self {
            url: url.to_owned(),
            target,
        }
    }

    pub fn to_json(&self) -> Json {
        json!({ "type": Self::TYPE, "url": self.url, "target": self.target.code() })
    }
}
