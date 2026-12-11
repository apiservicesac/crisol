use crisol_core::{FieldValues, Value};
use crisol_orm::{Environment, OrmError};
use serde_json::Value as Json;

use crate::models::User;

pub struct UserInvitations;

impl UserInvitations {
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

    pub async fn create(
        environment: &mut Environment,
        emails: &[String],
    ) -> Result<Vec<i64>, OrmError> {
        if emails.is_empty() {
            return Ok(Vec::new());
        }
        let company_id = environment.context().company_id();
        let rows = emails
            .iter()
            .map(|email| {
                let mut values = FieldValues::new()
                    .with("name", email.as_str())
                    .with("login", email.as_str())
                    .with("email", Value::Text(email.clone()));
                if let Some(company_id) = company_id {
                    values.insert("company_id", Value::Integer(company_id));
                    values.insert("company_ids", Value::Ids(vec![company_id]));
                }
                values
            })
            .collect();
        Ok(environment.create(User::NAME, rows).await?.ids().to_vec())
    }
}
