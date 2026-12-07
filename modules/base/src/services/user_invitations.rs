use crisol_core::{FieldValues, Value};
use crisol_orm::{Environment, OrmError};
use serde_json::Value as Json;

/// Users created from their email (General Settings' Invite New Users,
/// Odoo's `web_create_users`): login, email and name are the address.
/// Sending the invitation is `auth_signup`'s override.
pub struct UserInvitations;

impl UserInvitations {
    pub const MODEL: &'static str = "res.users";

    /// The addresses of the request: `{"emails": [..]}`, trimmed, without
    /// blanks and duplicates.
    pub fn emails(arguments: &Json) -> Vec<String> {
        let mut emails: Vec<String> = arguments
            .get("emails")
            .and_then(Json::as_array)
            .map(|values| {
                values
                    .iter()
                    .filter_map(Json::as_str)
                    .map(str::trim)
                    .filter(|email| !email.is_empty())
                    .map(str::to_lowercase)
                    .collect()
            })
            .unwrap_or_default();
        emails.sort();
        emails.dedup();
        emails
    }

    /// Creates one user per address with the caller's rights; answers their ids.
    pub async fn create(
        environment: &mut Environment,
        emails: &[String],
    ) -> Result<Vec<i64>, OrmError> {
        if emails.is_empty() {
            return Ok(Vec::new());
        }
        let rows = emails
            .iter()
            .map(|email| {
                FieldValues::new()
                    .with("name", email.as_str())
                    .with("login", email.as_str())
                    .with("email", Value::Text(email.clone()))
            })
            .collect();
        Ok(environment.create(Self::MODEL, rows).await?.ids().to_vec())
    }
}
