use serde_json::Value as Json;

use super::{Domain, DomainParser};
use crate::CrisolError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredDomain {
    text: String,
    json: Json,
}

impl StoredDomain {
    pub fn parse(text: &str) -> Result<Self, CrisolError> {
        let json = if text.trim().is_empty() {
            Json::Array(Vec::new())
        } else {
            serde_json::from_str(text).map_err(|error| {
                CrisolError::InvalidDomain(format!("invalid JSON `{text}`: {error}"))
            })?
        };
        Ok(Self {
            text: text.to_owned(),
            json,
        })
    }

    pub fn is_everything(&self) -> bool {
        self.json.as_array().is_some_and(Vec::is_empty)
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn json(&self) -> &Json {
        &self.json
    }

    pub fn domain(&self) -> Result<Domain, CrisolError> {
        DomainParser::parse(&self.json)
    }
}
