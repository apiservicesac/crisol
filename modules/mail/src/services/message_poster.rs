use chrono::Utc;
use crisol_core::{FieldValues, Value};
use crisol_module_base::services::XmlReferences;
use crisol_orm::{Environment, OrmError};
use serde_json::json;

use super::{CurrentPartner, FollowerSubscriptions, PostedMessage, RecipientNotifier};

/// Creates the messages of a record's chatter and tells the people they
/// concern (Odoo's `message_post` and `_message_log`). Access to the record
/// is checked by the caller; the message is written as the superuser.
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
        let author_id = CurrentPartner::of(environment).await?;
        let subtype_id = XmlReferences::record_id(environment, &posted.subtype_xmlid).await?;
        let record_name = environment
            .display_names(model, &[res_id])
            .await?
            .remove(&res_id);
        let mut values = FieldValues::new()
            .with("model", model)
            .with("res_id", res_id)
            .with("body", posted.body.as_str())
            .with("message_type", posted.message_type.as_str())
            .with("subtype_id", subtype_id)
            .with("is_internal", posted.is_note())
            .with("date", Value::DateTime(Utc::now()));
        if let Some(record_name) = &record_name {
            values.insert("record_name", Value::Text(record_name.clone()));
        }
        if let Some(subject) = &posted.subject {
            values.insert("subject", Value::Text(subject.clone()));
        }
        if let Some(author_id) = author_id {
            values.insert("author_id", Value::Integer(author_id));
            if let Some(email_from) = Self::formatted_email(environment, author_id).await? {
                values.insert("email_from", Value::Text(email_from));
            }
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
            Self::attachable(environment, model, res_id, &posted.attachment_ids).await?;
        environment.enter_sudo();
        let created = Self::create(environment, model, res_id, values, &attachment_ids).await;
        environment.leave_sudo();
        let message_id = created?;
        if let Some(author_id) = author_id
            && posted.message_type == PostedMessage::COMMENT
        {
            FollowerSubscriptions::subscribe(environment, model, &[res_id], &[author_id], None)
                .await?;
        }
        RecipientNotifier::notify(
            environment,
            message_id,
            model,
            res_id,
            subtype_id,
            posted,
            author_id,
        )
        .await?;
        Ok(message_id)
    }

    async fn create(
        environment: &mut Environment,
        model: &str,
        res_id: i64,
        values: FieldValues,
        attachment_ids: &[i64],
    ) -> Result<i64, OrmError> {
        let message_id = environment.create(Self::MODEL, vec![values]).await?.ids()[0];
        let message_identifier = format!(
            "<{message_id}.{}-crisol-{model}-{res_id}@crisol>",
            Utc::now().timestamp()
        );
        let mut message_values = FieldValues::new().with("message_id", message_identifier);
        if !attachment_ids.is_empty() {
            environment
                .browse(Self::ATTACHMENT_MODEL, attachment_ids.to_vec())
                .write(
                    environment,
                    FieldValues::new()
                        .with("res_model", model)
                        .with("res_id", res_id),
                )
                .await?;
            message_values.insert("attachment_ids", Value::Ids(attachment_ids.to_vec()));
        }
        environment
            .browse(Self::MODEL, vec![message_id])
            .write(environment, message_values)
            .await?;
        Ok(message_id)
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
        environment.enter_sudo();
        let rows = environment
            .browse(Self::ATTACHMENT_MODEL, attachment_ids.to_vec())
            .read(
                environment,
                &["id", "res_model", "res_id", "res_field", "create_uid"],
            )
            .await;
        environment.leave_sudo();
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
        environment.enter_sudo();
        let rows = environment
            .browse(Self::PARTNER_MODEL, vec![partner_id])
            .read(environment, &["name", "email"])
            .await;
        environment.leave_sudo();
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
