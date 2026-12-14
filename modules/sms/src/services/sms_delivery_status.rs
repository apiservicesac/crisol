use crisol_core::{Domain, FieldValues, Value};
use crisol_module_mail::models::{Notification, NotificationStatus};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::json;

use super::SmsFailure;
use crate::models::{Sms, SmsState, SmsTracker};

pub struct SmsDeliveryStatus;

impl SmsDeliveryStatus {
    pub const DELIVERED: [&'static str; 2] = ["delivered", "sent"];
    pub const FAILED: [&'static str; 5] = ["failed", "undelivered", "rejected", "expired", "error"];

    pub async fn track(
        environment: &mut Environment,
        sms_id: i64,
        uuid: &str,
    ) -> Result<(), OrmError> {
        let notifications = environment
            .search(
                Notification::NAME,
                &Domain::equal("notification_type", json!("sms"))
                    .and(Domain::equal("sms_id_int", json!(sms_id))),
                &SearchOptions::new().limit(1),
            )
            .await?;
        let mut values = FieldValues::new().with("sms_uuid", uuid);
        if let Some(notification_id) = notifications.ids().first() {
            values.insert("mail_notification_id", Value::Integer(*notification_id));
        }
        environment.create(SmsTracker::NAME, vec![values]).await?;
        Ok(())
    }

    pub async fn apply(
        environment: &mut Environment,
        uuid: &str,
        state: &str,
    ) -> Result<bool, OrmError> {
        let state = state.trim().to_lowercase();
        let (notification_values, sms_state) = if Self::DELIVERED.contains(&state.as_str()) {
            (
                FieldValues::new().with("notification_status", NotificationStatus::Sent.code()),
                SmsState::Sent,
            )
        } else if Self::FAILED.contains(&state.as_str()) {
            (
                FieldValues::new()
                    .with("notification_status", NotificationStatus::Bounce.code())
                    .with("failure_type", SmsFailure::SERVER)
                    .with(
                        "failure_reason",
                        format!("The gateway reported the message as {state}"),
                    ),
                SmsState::Error,
            )
        } else {
            return Ok(false);
        };
        let trackers = environment
            .search_read(
                SmsTracker::NAME,
                &Domain::equal("sms_uuid", json!(uuid)),
                &["mail_notification_id"],
                &SearchOptions::new(),
            )
            .await?;
        if trackers.is_empty() {
            return Ok(false);
        }
        let notification_ids: Vec<i64> = trackers
            .iter()
            .filter_map(|tracker| {
                tracker
                    .get("mail_notification_id")
                    .and_then(Value::as_integer)
            })
            .collect();
        if !notification_ids.is_empty() {
            environment
                .browse(Notification::NAME, notification_ids)
                .write(environment, notification_values)
                .await?;
        }
        let messages = environment
            .search(
                Sms::NAME,
                &Domain::equal("uuid", json!(uuid)),
                &SearchOptions::new(),
            )
            .await?;
        if !messages.is_empty() {
            messages
                .write(
                    environment,
                    FieldValues::new().with("state", sms_state.code()),
                )
                .await?;
        }
        Ok(true)
    }
}
