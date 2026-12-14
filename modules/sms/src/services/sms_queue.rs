use crate::models::{Sms, SmsState};
use crisol_module_mail::models::{Notification, NotificationStatus};
use std::time::Duration as StdDuration;

use chrono::Utc;
use crisol_core::{Domain, FieldValues, Order, Value};
use crisol_jobs::RetryPolicy;
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::json;

use super::{SmsDeliveryStatus, SmsFailure, SmsGateway, SmsGateways};

pub struct SmsQueue;

impl SmsQueue {
    pub const BATCH_SIZE: i64 = 100;
    pub const RETRY: RetryPolicy = RetryPolicy::new(
        3,
        StdDuration::from_secs(5 * 60),
        StdDuration::from_secs(60 * 60),
    );

    pub async fn process(environment: &mut Environment) -> Result<usize, OrmError> {
        let domain = Domain::equal("state", json!(SmsState::Outgoing.code()))
            .and(Domain::equal("to_delete", json!(false)))
            .and(
                Domain::equal("scheduled_date", json!(false))
                    .or(Domain::until("scheduled_date", Utc::now())),
            );
        let due = environment
            .as_superuser(async |environment| {
                environment
                    .search(
                        Sms::NAME,
                        &domain,
                        &SearchOptions::new()
                            .order(Order::by("id"))
                            .limit(Self::BATCH_SIZE),
                    )
                    .await
            })
            .await;
        let due = due?;
        Self::send(environment, due.ids()).await?;
        Ok(due.len())
    }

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
                &[
                    "id",
                    "state",
                    "to_delete",
                    "number",
                    "body",
                    "retry_count",
                    "uuid",
                ],
            )
            .await?;
        let queued: Vec<FieldValues> = messages
            .into_iter()
            .filter(|message| {
                message.get("state").and_then(Value::as_text) == Some(SmsState::Outgoing.code())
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
        gateway.send(&number, &text("body"), &text("uuid")).await
    }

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
                    .with("state", SmsState::Pending.code())
                    .with("failure_type", Value::Null)
                    .with("failure_reason", Value::Null)
                    .with("to_delete", true),
                FieldValues::new()
                    .with("notification_status", NotificationStatus::Pending.code())
                    .with("failure_type", Value::Null)
                    .with("failure_reason", Value::Null),
            ),
            Err(failure)
                if let Some(wait) = Self::RETRY
                    .retry_after(retries + 1)
                    .filter(|_| failure.delivery.temporary) =>
            {
                (
                    FieldValues::new()
                        .with("retry_count", retries + 1)
                        .with("failure_reason", failure.delivery.reason.as_str())
                        .with("scheduled_date", Value::DateTime(Utc::now() + wait)),
                    FieldValues::new()
                        .with("notification_status", NotificationStatus::Ready.code()),
                )
            }
            Err(failure) => (
                FieldValues::new()
                    .with("state", SmsState::Error.code())
                    .with(
                        "retry_count",
                        retries + i64::from(failure.delivery.temporary),
                    )
                    .with("failure_type", failure.failure_type)
                    .with("failure_reason", failure.delivery.reason.as_str()),
                FieldValues::new()
                    .with("notification_status", NotificationStatus::Exception.code())
                    .with("failure_type", failure.failure_type)
                    .with("failure_reason", failure.delivery.reason.as_str()),
            ),
        };
        Self::write_notifications(environment, &[sms_id], notification_values).await?;
        if outcome.is_ok()
            && let Some(uuid) = message
                .get("uuid")
                .and_then(Value::as_text)
                .filter(|uuid| !uuid.is_empty())
        {
            SmsDeliveryStatus::track(environment, sms_id, uuid).await?;
        }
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

    pub async fn requeue(environment: &mut Environment, ids: &[i64]) -> Result<(), OrmError> {
        Self::move_state(
            environment,
            ids,
            &[SmsState::Error.code(), SmsState::Canceled.code()],
            FieldValues::new()
                .with("state", SmsState::Outgoing.code())
                .with("failure_type", Value::Null)
                .with("failure_reason", Value::Null)
                .with("retry_count", 0)
                .with("scheduled_date", Value::Null),
            FieldValues::new()
                .with("notification_status", NotificationStatus::Ready.code())
                .with("failure_type", Value::Null)
                .with("failure_reason", Value::Null),
        )
        .await
    }

    pub async fn cancel(environment: &mut Environment, ids: &[i64]) -> Result<(), OrmError> {
        Self::move_state(
            environment,
            ids,
            &[SmsState::Outgoing.code(), SmsState::Error.code()],
            FieldValues::new().with("state", SmsState::Canceled.code()),
            FieldValues::new().with("notification_status", NotificationStatus::Canceled.code()),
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
