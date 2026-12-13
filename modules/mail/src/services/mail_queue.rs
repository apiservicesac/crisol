use crate::models::{MailState, NotificationStatus};
use std::time::Duration as StdDuration;

use chrono::Utc;
use crisol_core::{Domain, FieldValues, Order, Value};
use crisol_jobs::RetryPolicy;
use crisol_module_base::models::MailServer;
use crisol_module_base::services::{ConfigParameters, MailServerSettings};
use crisol_orm::{Attachment, Environment, OrmError, SearchOptions};
use crisol_transport::{
    DeliveryFailure, OutgoingAttachment, OutgoingEmail, SmtpDelivery, SmtpSettings,
};
use serde_json::json;

use super::MessagePoster;
use crate::models::{Mail, Notification};

pub struct MailQueue;

impl MailQueue {
    pub const BATCH_SIZE: i64 = 1000;
    pub const RETRY: RetryPolicy = RetryPolicy::new(
        3,
        StdDuration::from_secs(5 * 60),
        StdDuration::from_secs(60 * 60),
    );
    pub const DEFAULT_FROM_PARAMETER: &'static str = "mail.default.from";

    pub async fn process(environment: &mut Environment) -> Result<usize, OrmError> {
        let domain = Domain::equal("state", json!(MailState::Outgoing.code())).and(
            Domain::equal("scheduled_date", json!(false))
                .or(Domain::until("scheduled_date", Utc::now())),
        );
        let due = environment
            .as_superuser(async |environment| {
                environment
                    .search(
                        Mail::NAME,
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

    pub async fn failure(
        environment: &mut Environment,
        mail_id: i64,
    ) -> Result<Option<String>, OrmError> {
        let domain = Domain::equal("id", json!(mail_id))
            .and(Domain::equal("state", json!(MailState::Exception.code())));
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        Mail::NAME,
                        &domain,
                        &["failure_reason"],
                        &SearchOptions::new(),
                    )
                    .await
            })
            .await;
        Ok(rows?.first().map(|row| {
            row.get("failure_reason")
                .and_then(Value::as_text)
                .unwrap_or_default()
                .to_owned()
        }))
    }

    pub async fn send(environment: &mut Environment, ids: &[i64]) -> Result<(), OrmError> {
        environment
            .as_superuser(async |environment| Self::send_as_superuser(environment, ids).await)
            .await
    }

    async fn send_as_superuser(environment: &mut Environment, ids: &[i64]) -> Result<(), OrmError> {
        let mails = environment
            .browse(Mail::NAME, ids.to_vec())
            .read(
                environment,
                &[
                    "id",
                    "state",
                    "subject",
                    "body_html",
                    "body",
                    "email_from",
                    "author_id",
                    "email_to",
                    "email_cc",
                    "reply_to",
                    "recipient_ids",
                    "attachment_ids",
                    "message_id",
                    "mail_server_id",
                    "auto_delete",
                    "retry_count",
                ],
            )
            .await?;
        for mail in mails {
            if mail.get("state").and_then(Value::as_text) != Some(MailState::Outgoing.code()) {
                continue;
            }
            let outcome = Self::deliver(environment, &mail).await;
            Self::record(environment, &mail, outcome).await?;
        }
        Ok(())
    }

    async fn deliver(
        environment: &mut Environment,
        mail: &FieldValues,
    ) -> Result<(), DeliveryFailure> {
        let settings = Self::server(
            environment,
            mail.get("mail_server_id").and_then(Value::as_integer),
        )
        .await
        .map_err(|error| DeliveryFailure::permanent(error.to_string()))?;
        let base = Self::email(environment, mail)
            .await
            .map_err(|error| DeliveryFailure::permanent(error.to_string()))?;
        let recipients = Self::recipients(environment, mail)
            .await
            .map_err(|error| DeliveryFailure::permanent(error.to_string()))?;
        if recipients.is_empty() {
            return Err(DeliveryFailure::permanent(
                "Error without exception. Probably due to sending an email without computed recipients.",
            ));
        }
        for recipient in recipients {
            let email = OutgoingEmail {
                email_to: vec![recipient],
                ..base.clone()
            };
            SmtpDelivery::send(&settings, &email).await?;
        }
        Ok(())
    }

    async fn server(
        environment: &mut Environment,
        server_id: Option<i64>,
    ) -> Result<SmtpSettings, OrmError> {
        let server_id = match server_id {
            Some(server_id) => server_id,
            None => environment
                .search(
                    MailServer::NAME,
                    &crisol_core::Domain::all(),
                    &SearchOptions::new()
                        .order(Order::by("sequence").then_by("id"))
                        .limit(1),
                )
                .await?
                .ids()
                .first()
                .copied()
                .ok_or_else(|| {
                    crisol_core::CrisolError::UserError(
                        "No outgoing mail server is configured.".to_owned(),
                    )
                })?,
        };
        MailServerSettings::read(environment, server_id).await
    }

    async fn email(
        environment: &mut Environment,
        mail: &FieldValues,
    ) -> Result<OutgoingEmail, OrmError> {
        let text = |name: &str| {
            mail.get(name)
                .and_then(Value::as_text)
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .map(str::to_owned)
        };
        let author_email = match mail.get("author_id").and_then(Value::as_integer) {
            Some(author_id) => MessagePoster::formatted_email(environment, author_id).await?,
            None => None,
        };
        let email_from = match text("email_from").or(author_email) {
            Some(email_from) => email_from,
            None => ConfigParameters::get_str(environment, Self::DEFAULT_FROM_PARAMETER)
                .await?
                .ok_or_else(|| {
                    crisol_core::CrisolError::UserError(
                        "The email has no sender: set the author's email or the mail.default.from parameter.".to_owned(),
                    )
                })?,
        };
        Ok(OutgoingEmail {
            email_from,
            email_to: Vec::new(),
            email_cc: text("email_cc")
                .map(|cc| Self::split(&cc))
                .unwrap_or_default(),
            reply_to: text("reply_to"),
            subject: text("subject").unwrap_or_default(),
            body_html: text("body_html")
                .or_else(|| text("body"))
                .unwrap_or_default(),
            message_id: text("message_id"),
            attachments: Self::attachments(environment, mail).await?,
        })
    }

    async fn recipients(
        environment: &mut Environment,
        mail: &FieldValues,
    ) -> Result<Vec<String>, OrmError> {
        let mut recipients = Vec::new();
        if let Some(Value::Ids(partner_ids)) = mail.get("recipient_ids") {
            for partner_id in partner_ids {
                if let Some(address) =
                    MessagePoster::formatted_email(environment, *partner_id).await?
                {
                    recipients.push(address);
                }
            }
        }
        if let Some(email_to) = mail.get("email_to").and_then(Value::as_text) {
            recipients.extend(Self::split(email_to));
        }
        Ok(recipients)
    }

    async fn attachments(
        environment: &mut Environment,
        mail: &FieldValues,
    ) -> Result<Vec<OutgoingAttachment>, OrmError> {
        let Some(Value::Ids(ids)) = mail.get("attachment_ids") else {
            return Ok(Vec::new());
        };
        let Some(store) = environment.services().attachment_store.clone() else {
            return Ok(Vec::new());
        };
        let rows = environment
            .browse(Attachment::NAME, ids.clone())
            .read(environment, &["name", "mimetype", "checksum"])
            .await?;
        let mut attachments = Vec::with_capacity(rows.len());
        for row in rows {
            let Some(checksum) = row.get("checksum").and_then(Value::as_text) else {
                continue;
            };
            attachments.push(OutgoingAttachment {
                name: row
                    .get("name")
                    .and_then(Value::as_text)
                    .unwrap_or("file")
                    .to_owned(),
                mimetype: row
                    .get("mimetype")
                    .and_then(Value::as_text)
                    .unwrap_or("application/octet-stream")
                    .to_owned(),
                content: store.load(checksum).await?,
            });
        }
        Ok(attachments)
    }

    fn split(addresses: &str) -> Vec<String> {
        addresses
            .split([',', ';'])
            .map(str::trim)
            .filter(|address| !address.is_empty())
            .map(str::to_owned)
            .collect()
    }

    async fn record(
        environment: &mut Environment,
        mail: &FieldValues,
        outcome: Result<(), DeliveryFailure>,
    ) -> Result<(), OrmError> {
        let mail_id = mail
            .get("id")
            .and_then(Value::as_integer)
            .unwrap_or_default();
        let retries = mail
            .get("retry_count")
            .and_then(Value::as_integer)
            .unwrap_or_default();
        let (mail_values, notification_values) = match &outcome {
            Ok(()) => (
                FieldValues::new()
                    .with("state", MailState::Sent.code())
                    .with("failure_reason", Value::Null)
                    .with("failure_type", Value::Null),
                FieldValues::new()
                    .with("notification_status", NotificationStatus::Sent.code())
                    .with("failure_type", Value::Null)
                    .with("failure_reason", Value::Null),
            ),
            Err(failure)
                if let Some(wait) = Self::RETRY
                    .retry_after(retries + 1)
                    .filter(|_| failure.temporary) =>
            {
                (
                    FieldValues::new()
                        .with("retry_count", retries + 1)
                        .with("failure_reason", failure.reason.as_str())
                        .with("failure_type", "mail_smtp")
                        .with("scheduled_date", Value::DateTime(Utc::now() + wait)),
                    FieldValues::new()
                        .with("notification_status", NotificationStatus::Ready.code()),
                )
            }
            Err(failure) => (
                FieldValues::new()
                    .with("state", MailState::Exception.code())
                    .with("retry_count", retries + i64::from(failure.temporary))
                    .with("failure_reason", failure.reason.as_str())
                    .with("failure_type", "mail_smtp"),
                FieldValues::new()
                    .with("notification_status", NotificationStatus::Exception.code())
                    .with("failure_type", "mail_smtp")
                    .with("failure_reason", failure.reason.as_str()),
            ),
        };
        let domain = Domain::equal("mail_mail_id", json!(mail_id));
        let notifications = environment
            .search(Notification::NAME, &domain, &SearchOptions::new())
            .await?;
        notifications
            .write(environment, notification_values)
            .await?;
        let auto_delete = mail.get("auto_delete") == Some(&Value::Boolean(true));
        if outcome.is_ok() && auto_delete {
            return environment
                .browse(Mail::NAME, vec![mail_id])
                .unlink(environment)
                .await;
        }
        environment
            .browse(Mail::NAME, vec![mail_id])
            .write(environment, mail_values)
            .await
    }

    pub async fn requeue(environment: &mut Environment, ids: &[i64]) -> Result<(), OrmError> {
        Self::move_state(
            environment,
            ids,
            &[MailState::Exception.code(), MailState::Cancel.code()],
            MailState::Outgoing.code(),
        )
        .await
    }

    pub async fn cancel(environment: &mut Environment, ids: &[i64]) -> Result<(), OrmError> {
        Self::move_state(
            environment,
            ids,
            &[MailState::Outgoing.code(), MailState::Exception.code()],
            MailState::Cancel.code(),
        )
        .await
    }

    async fn move_state(
        environment: &mut Environment,
        ids: &[i64],
        from: &[&str],
        to: &str,
    ) -> Result<(), OrmError> {
        let domain = Domain::is_in("id", json!(ids)).and(Domain::is_in("state", json!(from)));

        environment
            .as_superuser(async |environment| {
                let mails = environment
                    .search(Mail::NAME, &domain, &SearchOptions::new())
                    .await?;
                mails
                    .write(
                        environment,
                        FieldValues::new()
                            .with("state", to)
                            .with("retry_count", 0_i64)
                            .with("scheduled_date", Value::Null),
                    )
                    .await
            })
            .await
    }
}
