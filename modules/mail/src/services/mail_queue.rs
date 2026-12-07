use chrono::{Duration, Utc};
use crisol_core::{DomainParser, FieldValues, Value};
use crisol_module_base::services::{ConfigParameters, MailServerSettings};
use crisol_orm::{Environment, OrmError, SearchOptions};
use crisol_transport::{
    DeliveryFailure, OutgoingAttachment, OutgoingEmail, SmtpDelivery, SmtpSettings,
};
use serde_json::json;

use super::MessagePoster;

/// The outgoing mail queue (Odoo's `mail.mail` `process_email_queue` and
/// `send`): sends each queued email to every recipient through the mail
/// server it names or the one with the lowest sequence. A sent email
/// becomes `sent` (or is deleted with `auto_delete`); a temporary failure
/// (the server is down, a 4xx reply) is retried later with a growing wait,
/// `MAX_RETRIES` times; anything else makes it `exception`. The
/// notifications of its recipients follow.
pub struct MailQueue;

impl MailQueue {
    pub const MODEL: &'static str = "mail.mail";
    pub const SERVER_MODEL: &'static str = "ir.mail_server";
    pub const NOTIFICATION_MODEL: &'static str = "mail.notification";
    pub const PARTNER_MODEL: &'static str = "res.partner";
    pub const ATTACHMENT_MODEL: &'static str = "ir.attachment";
    pub const OUTGOING: &'static str = "outgoing";
    pub const SENT: &'static str = "sent";
    pub const EXCEPTION: &'static str = "exception";
    pub const CANCEL: &'static str = "cancel";
    /// How many emails one run of the queue sends at most.
    pub const BATCH_SIZE: i64 = 1000;
    /// Temporary failures before an email is given up.
    pub const MAX_RETRIES: i64 = 3;
    /// The wait after the first temporary failure, doubled each time.
    pub const FIRST_RETRY_MINUTES: i64 = 5;
    /// Odoo's parameter holding the sender when a mail has none.
    pub const DEFAULT_FROM_PARAMETER: &'static str = "mail.default.from";

    /// Sends the due outgoing emails (the scheduled action's job).
    pub async fn process(environment: &mut Environment) -> Result<usize, OrmError> {
        let domain = DomainParser::parse(&json!([
            ["state", "=", Self::OUTGOING],
            "|",
            ["scheduled_date", "=", false],
            ["scheduled_date", "<=", Utc::now().to_rfc3339()]
        ]))?;
        let due = environment
            .as_superuser(async |environment| {
                environment
                    .search(
                        Self::MODEL,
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

    /// The failure of an email the queue gave up on, if it did (a sent
    /// email may be deleted already).
    pub async fn failure(
        environment: &mut Environment,
        mail_id: i64,
    ) -> Result<Option<String>, OrmError> {
        let domain = DomainParser::parse(&json!([
            ["id", "=", mail_id],
            ["state", "=", Self::EXCEPTION]
        ]))?;
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        Self::MODEL,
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

    /// Sends the given emails that are still outgoing.
    pub async fn send(environment: &mut Environment, ids: &[i64]) -> Result<(), OrmError> {
        environment
            .as_superuser(async |environment| Self::send_as_superuser(environment, ids).await)
            .await
    }

    async fn send_as_superuser(environment: &mut Environment, ids: &[i64]) -> Result<(), OrmError> {
        let mails = environment
            .browse(Self::MODEL, ids.to_vec())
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
            if mail.get("state").and_then(Value::as_text) != Some(Self::OUTGOING) {
                continue;
            }
            let outcome = Self::deliver(environment, &mail).await;
            Self::record(environment, &mail, outcome).await?;
        }
        Ok(())
    }

    /// Sends one email to each of its recipients; the first failure stops.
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
                    Self::SERVER_MODEL,
                    &crisol_core::Domain::all(),
                    &SearchOptions::new().order("sequence, id").limit(1),
                )
                .await?
                .ids()
                .first()
                .copied()
                .ok_or_else(|| {
                    crisol_core::CrisolError::Validation(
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
                    crisol_core::CrisolError::Validation(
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

    /// `"Name" <email>` of each recipient partner, then the raw addresses.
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
        let Some(store) = environment.attachment_store().cloned() else {
            return Ok(Vec::new());
        };
        let rows = environment
            .browse(Self::ATTACHMENT_MODEL, ids.clone())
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

    /// Writes the outcome on the email and its notifications.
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
                    .with("state", Self::SENT)
                    .with("failure_reason", Value::Null)
                    .with("failure_type", Value::Null),
                FieldValues::new()
                    .with("notification_status", Self::SENT)
                    .with("failure_type", Value::Null)
                    .with("failure_reason", Value::Null),
            ),
            Err(failure) if failure.temporary && retries + 1 < Self::MAX_RETRIES => {
                let wait = Self::FIRST_RETRY_MINUTES * (1 << retries);
                (
                    FieldValues::new()
                        .with("retry_count", retries + 1)
                        .with("failure_reason", failure.reason.as_str())
                        .with("failure_type", "mail_smtp")
                        .with(
                            "scheduled_date",
                            Value::DateTime(Utc::now() + Duration::minutes(wait)),
                        ),
                    FieldValues::new().with("notification_status", "ready"),
                )
            }
            Err(failure) => (
                FieldValues::new()
                    .with("state", Self::EXCEPTION)
                    .with("retry_count", retries + i64::from(failure.temporary))
                    .with("failure_reason", failure.reason.as_str())
                    .with("failure_type", "mail_smtp"),
                FieldValues::new()
                    .with("notification_status", Self::EXCEPTION)
                    .with("failure_type", "mail_smtp")
                    .with("failure_reason", failure.reason.as_str()),
            ),
        };
        let domain = DomainParser::parse(&json!([["mail_mail_id", "=", mail_id]]))?;
        let notifications = environment
            .search(Self::NOTIFICATION_MODEL, &domain, &SearchOptions::new())
            .await?;
        notifications
            .write(environment, notification_values)
            .await?;
        let auto_delete = mail.get("auto_delete") == Some(&Value::Boolean(true));
        if outcome.is_ok() && auto_delete {
            return environment
                .browse(Self::MODEL, vec![mail_id])
                .unlink(environment)
                .await;
        }
        environment
            .browse(Self::MODEL, vec![mail_id])
            .write(environment, mail_values)
            .await
    }

    /// Retry: failed or cancelled emails go back to the queue.
    pub async fn requeue(environment: &mut Environment, ids: &[i64]) -> Result<(), OrmError> {
        Self::move_state(
            environment,
            ids,
            &[Self::EXCEPTION, Self::CANCEL],
            Self::OUTGOING,
        )
        .await
    }

    /// Cancel: outgoing or failed emails are not sent.
    pub async fn cancel(environment: &mut Environment, ids: &[i64]) -> Result<(), OrmError> {
        Self::move_state(
            environment,
            ids,
            &[Self::OUTGOING, Self::EXCEPTION],
            Self::CANCEL,
        )
        .await
    }

    async fn move_state(
        environment: &mut Environment,
        ids: &[i64],
        from: &[&str],
        to: &str,
    ) -> Result<(), OrmError> {
        let domain = DomainParser::parse(&json!([["id", "in", ids], ["state", "in", from]]))?;

        environment
            .as_superuser(async |environment| {
                let mails = environment
                    .search(Self::MODEL, &domain, &SearchOptions::new())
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
