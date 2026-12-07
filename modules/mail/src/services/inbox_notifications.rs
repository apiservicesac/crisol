use chrono::Utc;
use crisol_core::{DomainParser, FieldValues, Value};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::json;

use super::CurrentPartner;

/// The user's inbox: their unread inbox notifications (Odoo's needaction
/// messages), marked read one by one or all at once.
pub struct InboxNotifications;

impl InboxNotifications {
    pub const MODEL: &'static str = "mail.notification";

    /// Marks the given notifications of the user read; all of their unread
    /// inbox notifications when none is given.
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
                    .search(Self::MODEL, &domain, &SearchOptions::new())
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
