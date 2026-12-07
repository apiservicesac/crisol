use serde_json::Value as Json;

use crate::{PermissionSubject, SecurityError};

/// Replaces the `${name}` strings of a grant domain with the subject's
/// values (`${user_id}`, `${company_ids}`...).
pub struct DomainPlaceholders;

impl DomainPlaceholders {
    pub fn substitute(domain: &Json, subject: &PermissionSubject) -> Result<Json, SecurityError> {
        Ok(match domain {
            Json::String(text) => match Self::name(text) {
                Some(name) => subject.placeholder(name).ok_or_else(|| {
                    SecurityError::InvalidPermission(format!("unknown placeholder `{text}`"))
                })?,
                None => domain.clone(),
            },
            Json::Array(items) => Json::Array(
                items
                    .iter()
                    .map(|item| Self::substitute(item, subject))
                    .collect::<Result<_, _>>()?,
            ),
            other => other.clone(),
        })
    }

    fn name(text: &str) -> Option<&str> {
        text.strip_prefix("${")
            .and_then(|rest| rest.strip_suffix('}'))
    }
}
