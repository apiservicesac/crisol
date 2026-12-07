use std::collections::hash_map::RandomState;
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{BuildHasher, Hasher};

use chrono::Utc;
use crisol_core::{FieldValues, Value};
use crisol_module_base::services::XmlReferences;
use crisol_orm::{Environment, OrmError};
use serde_json::json;

use super::{CurrentPartner, FollowerSubscriptions, PostedMessage, RecipientNotifier};

/// Creates the messages of records' chatters and tells the people they
/// concern (Odoo's `message_post`, `_message_log` and `_message_log_batch`).
/// Access to the records is checked by the caller; messages are written as
/// the superuser. Posting on many records costs the same few statements as
/// posting on one: the author, subtypes and record names are resolved
/// once, and the messages, their tracking values, followers and
/// notifications are created in bulk.
pub struct MessagePoster;

impl MessagePoster {
    pub const MODEL: &'static str = "mail.message";
    pub const ATTACHMENT_MODEL: &'static str = "ir.attachment";
    pub const PARTNER_MODEL: &'static str = "res.partner";

    /// Posts `posted` on the record as the environment's user; answers the
    /// message id.
    pub async fn post(
        environment: &mut Environment,
        model: &str,
        res_id: i64,
        posted: &PostedMessage,
    ) -> Result<i64, OrmError> {
        let ids = Self::post_many(environment, model, &[(res_id, posted.clone())]).await?;
        Ok(ids.first().copied().unwrap_or_default())
    }

    /// Posts one message per `(record id, message)` as the environment's
    /// user; answers the message ids, in order.
    pub async fn post_many(
        environment: &mut Environment,
        model: &str,
        messages: &[(i64, PostedMessage)],
    ) -> Result<Vec<i64>, OrmError> {
        if messages.is_empty() {
            return Ok(Vec::new());
        }
        let author_id = CurrentPartner::of(environment).await?;
        let email_from = match author_id {
            Some(author_id) => Self::formatted_email(environment, author_id).await?,
            None => None,
        };
        let mut subtypes = BTreeMap::new();
        for (_, posted) in messages {
            if !subtypes.contains_key(&posted.subtype_xmlid) {
                let subtype_id =
                    XmlReferences::record_id(environment, &posted.subtype_xmlid).await?;
                subtypes.insert(posted.subtype_xmlid.clone(), subtype_id);
            }
        }
        let res_ids: Vec<i64> = messages
            .iter()
            .map(|(res_id, _)| *res_id)
            .collect::<BTreeSet<i64>>()
            .into_iter()
            .collect();
        let record_names = environment.display_names(model, &res_ids).await?;
        let nonce = Self::nonce();
        let mut rows = Vec::with_capacity(messages.len());
        let mut attached = Vec::new();
        for (index, (res_id, posted)) in messages.iter().enumerate() {
            let mut values = FieldValues::new()
                .with("model", model)
                .with("res_id", *res_id)
                .with("body", posted.body.as_str())
                .with("message_type", posted.message_type.as_str())
                .with("subtype_id", subtypes[&posted.subtype_xmlid])
                .with("is_internal", posted.is_note())
                .with("date", Value::DateTime(Utc::now()))
                .with(
                    "message_id",
                    format!("<{nonce}.{index}-crisol-{model}-{res_id}@crisol>"),
                );
            if let Some(record_name) = record_names.get(res_id) {
                values.insert("record_name", Value::Text(record_name.clone()));
            }
            if let Some(subject) = &posted.subject {
                values.insert("subject", Value::Text(subject.clone()));
            }
            if let Some(author_id) = author_id {
                values.insert("author_id", Value::Integer(author_id));
            }
            if let Some(email_from) = &email_from {
                values.insert("email_from", Value::Text(email_from.clone()));
            }
            if !posted.partner_ids.is_empty() {
                values.insert("partner_ids", Value::Ids(posted.partner_ids.clone()));
            }
            if let Some(activity_type_id) = posted.mail_activity_type_id {
                values.insert("mail_activity_type_id", Value::Integer(activity_type_id));
            }
            if !posted.tracking_values.is_empty() {
                values.insert(
                    "tracking_value_ids",
                    Value::Children(posted.tracking_values.clone()),
                );
            }
            let attachment_ids =
                Self::attachable(environment, model, *res_id, &posted.attachment_ids).await?;
            if !attachment_ids.is_empty() {
                values.insert("attachment_ids", Value::Ids(attachment_ids.clone()));
                attached.push((*res_id, attachment_ids));
            }
            rows.push(values);
        }
        let created = environment
            .as_superuser(async |environment| {
                Self::create(environment, model, rows, &attached).await
            })
            .await;
        let message_ids = created?;
        if let Some(author_id) = author_id {
            let commented: Vec<i64> = messages
                .iter()
                .filter(|(_, posted)| posted.message_type == PostedMessage::COMMENT)
                .map(|(res_id, _)| *res_id)
                .collect();
            FollowerSubscriptions::subscribe(environment, model, &commented, &[author_id], None)
                .await?;
        }
        let notified: Vec<(i64, i64, i64, &PostedMessage)> = message_ids
            .iter()
            .zip(messages)
            .map(|(message_id, (res_id, posted))| {
                (
                    *message_id,
                    *res_id,
                    subtypes[&posted.subtype_xmlid],
                    posted,
                )
            })
            .collect();
        RecipientNotifier::notify_many(environment, model, &notified, author_id).await?;
        Ok(message_ids)
    }

    /// Creates the messages and moves their attachments onto their records.
    async fn create(
        environment: &mut Environment,
        model: &str,
        rows: Vec<FieldValues>,
        attached: &[(i64, Vec<i64>)],
    ) -> Result<Vec<i64>, OrmError> {
        let message_ids = environment.create(Self::MODEL, rows).await?.ids().to_vec();
        for (res_id, attachment_ids) in attached {
            environment
                .browse(Self::ATTACHMENT_MODEL, attachment_ids.clone())
                .write(
                    environment,
                    FieldValues::new()
                        .with("res_model", model)
                        .with("res_id", *res_id),
                )
                .await?;
        }
        Ok(message_ids)
    }

    /// What makes the `Message-Id` of the messages of one call unique: the
    /// time and a random number (Odoo's `generate_tracking_message_id`),
    /// from the randomly seeded keys of the standard library's hasher.
    fn nonce() -> String {
        let random = RandomState::new().build_hasher().finish();
        format!("{}.{random:016x}", Utc::now().timestamp_micros())
    }

    /// The attachments a message may take: those already on the record,
    /// and those of no record (just uploaded) that the poster uploaded
    /// (Odoo's `_check_attachments_access`); the superuser takes any.
    async fn attachable(
        environment: &mut Environment,
        model: &str,
        res_id: i64,
        attachment_ids: &[i64],
    ) -> Result<Vec<i64>, OrmError> {
        if attachment_ids.is_empty() {
            return Ok(Vec::new());
        }
        let uploader = environment
            .enforces_access()
            .then(|| environment.user_id())
            .flatten();
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Self::ATTACHMENT_MODEL, attachment_ids.to_vec())
                    .read(
                        environment,
                        &["id", "res_model", "res_id", "res_field", "create_uid"],
                    )
                    .await
            })
            .await;
        Ok(rows?
            .iter()
            .filter(|row| {
                let res_model = row.get("res_model").and_then(Value::as_text);
                let attached_id = row.get("res_id").and_then(Value::as_integer).unwrap_or(0);
                let created_by = row.get("create_uid").and_then(Value::as_integer);
                let unattached = attached_id == 0
                    && uploader.is_none_or(|uploader| created_by == Some(uploader));
                let on_record = res_model == Some(model) && attached_id == res_id;
                row.get("res_field").is_none_or(Value::is_null) && (unattached || on_record)
            })
            .filter_map(|row| row.get("id").and_then(Value::as_integer))
            .collect())
    }

    /// `"Name" <email>` of a contact with an email.
    pub async fn formatted_email(
        environment: &mut Environment,
        partner_id: i64,
    ) -> Result<Option<String>, OrmError> {
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Self::PARTNER_MODEL, vec![partner_id])
                    .read(environment, &["name", "email"])
                    .await
            })
            .await;
        let rows = rows?;
        let Some(row) = rows.first() else {
            return Ok(None);
        };
        let email = row.get("email").and_then(Value::as_text).map(str::trim);
        let name = row.get("name").and_then(Value::as_text).unwrap_or_default();
        Ok(email
            .filter(|email| !email.is_empty())
            .map(|email| json!(name).to_string() + " <" + email + ">"))
    }
}
