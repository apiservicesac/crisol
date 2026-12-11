use chrono::Utc;
use crisol_core::{DomainParser, FieldValues, Value};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::json;

use super::CurrentPartner;
use crate::models::Notification;

pub struct InboxNotifications;

impl InboxNotifications {
    pub async fn mark_as_read(environment: &mut Environment, ids: &[i64]) -> Result<(), OrmError> {
        let Some(partner_id) = CurrentPartner::of(environment).await? else {
            return Ok(());
        };
        let mut conditions = vec![
            json!(["res_partner_id", "=", partner_id]),
            json!(["notification_type", "=", "inbox"]),
            json!(["is_read", "=", false]),
        ];
        if !ids.is_empty() {
            conditions.push(json!(["id", "in", ids]));
        }
        let domain = DomainParser::parse(&serde_json::Value::Array(conditions))?;

        environment
            .as_superuser(async |environment| {
                let unread = environment
                    .search(Notification::NAME, &domain, &SearchOptions::new())
                    .await?;
                unread
                    .write(
                        environment,
                        FieldValues::new()
                            .with("is_read", true)
                            .with("read_date", Value::DateTime(Utc::now())),
                    )
                    .await
            })
            .await
    }
}
