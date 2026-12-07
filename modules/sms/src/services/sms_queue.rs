use chrono::{Duration, Utc};
use crisol_core::{Domain, DomainOperator, FieldValues, Value};
use crisol_module_mail::models::Notification;
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::json;

use super::{SmsFailure, SmsGateway, SmsGateways};
use crate::models::Sms;

/// The outgoing SMS queue (Odoo's `sms.sms` `_process_queue` and `send`):
/// each queued message goes to the configured gateway. A message the
/// gateway takes becomes "Sent" and is marked for deletion; a temporary
/// failure is retried later with a growing wait, `MAX_RETRIES` times;
/// anything else makes it an error with its reason. The SMS notification
/// of the message follows.
pub struct SmsQueue;

impl SmsQueue {
    pub const OUTGOING: &'static str = "outgoing";
    pub const SENT: &'static str = "pending";
    pub const ERROR: &'static str = "error";
    pub const CANCELED: &'static str = "canceled";
    /// How many messages one run of the queue sends at most.
    pub const BATCH_SIZE: i64 = 100;
    /// Temporary failures before a message is given up.
    pub const MAX_RETRIES: i64 = 3;
    /// The wait after the first temporary failure, doubled each time.
    pub const FIRST_RETRY_MINUTES: i64 = 5;

    /// Sends the due queued messages (the scheduled action's job).
    pub async fn process(environment: &mut Environment) -> Result<usize, OrmError> {
        let domain = Domain::equal("state", json!(Self::OUTGOING))
            .and(Domain::equal("to_delete", json!(false)))
            .and(
                Domain::equal("scheduled_date", json!(false)).or(Domain::condition(
                    "scheduled_date",
                    DomainOperator::LessOrEqual,
                    json!(Utc::now().to_rfc3339()),
                )),
            );
        let due = environment
            .as_superuser(async |environment| {
                environment
                    .search(
                        Sms::NAME,
                        &domain,
                        &SearchOptions::new().order("id").limit(Self::BATCH_SIZE),
                    )
                    .await
            })
            .await;
        let due = due?;
        Self::send(environment, due.ids()).await?;
        Ok(due.len())
    }

    /// Sends the given messages that are still queued.
    pub async fn send(environment: &mut Environment, ids: &[i64]) -> Result<(), OrmError> {
        environment
            .as_superuser(async |environment| Self::send_as_superuser(environment, ids).await)
            .await
    }

    async fn send_as_superuser(environment: &mut Environment, ids: &[i64]) -> Result<(), OrmError> {
        let messages = environment
            .browse(Sms::NAME, ids.to_vec())
            .read(
                environment,
                &["id", "state", "to_delete", "number", "body", "retry_count"],
            )
            .await?;
        let queued: Vec<FieldValues> = messages
            .into_iter()
            .filter(|message| {
                message.get("state").and_then(Value::as_text) == Some(Self::OUTGOING)
                    && message.get("to_delete") != Some(&Value::Boolean(true))
            })
            .collect();
        if queued.is_empty() {
            return Ok(());
        }
        let gateway = SmsGateways::configured(environment).await?;
        for message in queued {
            let outcome = match &gateway {
                Ok(gateway) => Self::deliver(gateway.as_ref(), &message).await,
                Err(failure) => Err(failure.clone()),
            };
            Self::record(environment, &message, outcome).await?;
        }
        Ok(())
    }

    async fn deliver(gateway: &dyn SmsGateway, message: &FieldValues) -> Result<(), SmsFailure> {
        let text = |name: &str| {
            message
                .get(name)
                .and_then(Value::as_text)
                .unwrap_or_default()
                .to_owned()
        };
        let number = text("number");
        if number.trim().is_empty() {
            return Err(SmsFailure::number_missing());
        }
        gateway.send(&number, &text("body")).await
    }

    /// Writes the outcome on the message and its notification.
    async fn record(
        environment: &mut Environment,
        message: &FieldValues,
        outcome: Result<(), SmsFailure>,
    ) -> Result<(), OrmError> {
        let sms_id = message
            .get("id")
            .and_then(Value::as_integer)
            .unwrap_or_default();
        let retries = message
            .get("retry_count")
            .and_then(Value::as_integer)
            .unwrap_or_default();
        let (sms_values, notification_values) = match &outcome {
            Ok(()) => (
                FieldValues::new()
                    .with("state", Self::SENT)
                    .with("failure_type", Value::Null)
                    .with("failure_reason", Value::Null)
                    .with("to_delete", true),
                FieldValues::new()
                    .with("notification_status", Self::SENT)
                    .with("failure_type", Value::Null)
                    .with("failure_reason", Value::Null),
            ),
            Err(failure) if failure.delivery.temporary && retries + 1 < Self::MAX_RETRIES => {
                let wait = Self::FIRST_RETRY_MINUTES * (1 << retries);
                (
                    FieldValues::new()
                        .with("retry_count", retries + 1)
                        .with("failure_reason", failure.delivery.reason.as_str())
                        .with(
                            "scheduled_date",
                            Value::DateTime(Utc::now() + Duration::minutes(wait)),
                        ),
                    FieldValues::new().with("notification_status", "ready"),
                )
            }
            Err(failure) => (
                FieldValues::new()
                    .with("state", Self::ERROR)
                    .with(
                        "retry_count",
                        retries + i64::from(failure.delivery.temporary),
                    )
                    .with("failure_type", failure.failure_type)
                    .with("failure_reason", failure.delivery.reason.as_str()),
                FieldValues::new()
                    .with("notification_status", "exception")
                    .with("failure_type", failure.failure_type)
                    .with("failure_reason", failure.delivery.reason.as_str()),
            ),
        };
        Self::write_notifications(environment, &[sms_id], notification_values).await?;
        environment
            .browse(Sms::NAME, vec![sms_id])
            .write(environment, sms_values)
            .await
    }

    async fn write_notifications(
        environment: &mut Environment,
        sms_ids: &[i64],
        values: FieldValues,
    ) -> Result<(), OrmError> {
        let domain = Domain::equal("notification_type", json!("sms"))
            .and(Domain::is_in("sms_id_int", json!(sms_ids)));
        let notifications = environment
            .search(Notification::NAME, &domain, &SearchOptions::new())
            .await?;
        notifications.write(environment, values).await
    }

    /// Retry: failed or cancelled messages go back to the queue.
    pub async fn requeue(environment: &mut Environment, ids: &[i64]) -> Result<(), OrmError> {
        Self::move_state(
            environment,
            ids,
            &[Self::ERROR, Self::CANCELED],
            FieldValues::new()
                .with("state", Self::OUTGOING)
                .with("failure_type", Value::Null)
                .with("failure_reason", Value::Null)
                .with("retry_count", 0)
                .with("scheduled_date", Value::Null),
            FieldValues::new()
                .with("notification_status", "ready")
                .with("failure_type", Value::Null)
                .with("failure_reason", Value::Null),
        )
        .await
    }

    /// Cancel: queued or failed messages are not sent.
    pub async fn cancel(environment: &mut Environment, ids: &[i64]) -> Result<(), OrmError> {
        Self::move_state(
            environment,
            ids,
            &[Self::OUTGOING, Self::ERROR],
            FieldValues::new().with("state", Self::CANCELED),
            FieldValues::new().with("notification_status", "canceled"),
        )
        .await
    }

    async fn move_state(
        environment: &mut Environment,
        ids: &[i64],
        from: &[&str],
        sms_values: FieldValues,
        notification_values: FieldValues,
    ) -> Result<(), OrmError> {
        let domain = Domain::is_in("id", json!(ids)).and(Domain::is_in("state", json!(from)));
        let messages = environment
            .search(Sms::NAME, &domain, &SearchOptions::new())
            .await?;
        if messages.is_empty() {
            return Ok(());
        }
        let moved = messages.ids().to_vec();
        messages.write(environment, sms_values).await?;

        environment
            .as_superuser(async |environment| {
                Self::write_notifications(environment, &moved, notification_values).await
            })
            .await
    }
}
