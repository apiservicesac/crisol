use crisol_core::{FieldValues, Value};
use crisol_module_mail::models::{Message, Notification};
use crisol_module_mail::services::{EmailLayout, MessagePoster, PostedMessage};
use crisol_module_phone_validation::services::{PhoneCountry, PhoneNumbers};
use crisol_orm::{Environment, OrmError};

use super::{SmsFailure, SmsQueue, SmsRecipient};
use crate::models::Sms;

/// Sends an SMS about a record and logs it in its chatter (Odoo's
/// `_message_sms` and `_notify_thread_by_sms`): an SMS note, one queued
/// `sms.sms` per recipient (numbers in E.164 when they can be read) and
/// its SMS notification. The queue sends them after the commit.
pub struct SmsPoster;

impl SmsPoster {
    pub const MESSAGE_TYPE: &'static str = "sms";
    pub const NOTIFICATION_TYPE: &'static str = "sms";

    /// Answers the message's id.
    pub async fn post(
        environment: &mut Environment,
        model: &str,
        res_id: i64,
        text: &str,
        recipients: &[SmsRecipient],
        country: &PhoneCountry,
    ) -> Result<i64, OrmError> {
        let body = format!("<p>{}</p>", EmailLayout::escape(text).replace('\n', "<br>"));
        let posted = PostedMessage::note(&body).message_type(Self::MESSAGE_TYPE);
        let message_id = MessagePoster::post(environment, model, res_id, &posted).await?;
        let author_id = environment
            .browse(Message::NAME, vec![message_id])
            .read(environment, &["author_id"])
            .await?
            .first()
            .and_then(|row| row.get("author_id"))
            .and_then(Value::as_integer);
        let queued = environment
            .as_superuser(async |environment| {
                Self::queue(
                    environment,
                    message_id,
                    author_id,
                    text,
                    recipients,
                    country,
                )
                .await
            })
            .await;
        queued?;
        Ok(message_id)
    }

    /// Queues SMS to numbers, without a message (the composer's numbers mode).
    pub async fn send_to_numbers(
        environment: &mut Environment,
        text: &str,
        numbers: &[String],
        country: &PhoneCountry,
    ) -> Result<Vec<i64>, OrmError> {
        let rows: Vec<FieldValues> = numbers
            .iter()
            .map(|number| Self::sms_values(text, None, Some(number), country, None))
            .collect();
        let created = environment
            .as_superuser(async |environment| environment.create(Sms::NAME, rows).await)
            .await;
        Ok(created?.ids().to_vec())
    }

    async fn queue(
        environment: &mut Environment,
        message_id: i64,
        author_id: Option<i64>,
        text: &str,
        recipients: &[SmsRecipient],
        country: &PhoneCountry,
    ) -> Result<(), OrmError> {
        for recipient in recipients {
            let values = Self::sms_values(
                text,
                recipient.partner_id,
                recipient.number.as_deref(),
                country,
                Some(message_id),
            );
            let number = values.get("number").cloned().unwrap_or(Value::Null);
            let missing = values.get("state").and_then(Value::as_text) == Some(SmsQueue::ERROR);
            let sms_id = environment.create(Sms::NAME, vec![values]).await?.ids()[0];
            let mut notification = FieldValues::new()
                .with("mail_message_id", message_id)
                .with("notification_type", Self::NOTIFICATION_TYPE)
                .with("sms_id_int", sms_id)
                .with("sms_number", number)
                .with("is_read", true)
                .with(
                    "notification_status",
                    if missing { "exception" } else { "ready" },
                );
            if missing {
                notification.insert("failure_type", Value::from(SmsFailure::NUMBER_MISSING));
            }
            if let Some(partner_id) = recipient.partner_id {
                notification.insert("res_partner_id", Value::Integer(partner_id));
            }
            if let Some(author_id) = author_id {
                notification.insert("author_id", Value::Integer(author_id));
            }
            environment
                .create(Notification::NAME, vec![notification])
                .await?;
        }
        Ok(())
    }

    fn sms_values(
        text: &str,
        partner_id: Option<i64>,
        number: Option<&str>,
        country: &PhoneCountry,
        message_id: Option<i64>,
    ) -> FieldValues {
        let number = number.map(str::trim).filter(|number| !number.is_empty());
        let mut values = FieldValues::new().with("body", text);
        match number {
            Some(number) => {
                let formatted =
                    PhoneNumbers::sanitize(number, country).unwrap_or_else(|| number.to_owned());
                values.insert("number", Value::Text(formatted));
                values.insert("state", Value::from(SmsQueue::OUTGOING));
            }
            None => {
                values.insert("state", Value::from(SmsQueue::ERROR));
                values.insert("failure_type", Value::from(SmsFailure::NUMBER_MISSING));
            }
        }
        if let Some(partner_id) = partner_id {
            values.insert("partner_id", Value::Integer(partner_id));
        }
        if let Some(message_id) = message_id {
            values.insert("mail_message_id", Value::Integer(message_id));
        }
        values
    }
}
