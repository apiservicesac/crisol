use std::collections::BTreeMap;
use std::collections::HashMap;

use chrono::Utc;
use crisol_core::{ExternalIdentifier, FieldValues, Value};

use super::PostedMessage;
use crate::models::Message;

pub struct MessageHeader {
    pub author_id: Option<i64>,
    pub email_from: Option<String>,
    pub nonce: String,
    pub record_names: HashMap<i64, String>,
    pub subtypes: BTreeMap<ExternalIdentifier, i64>,
}

impl MessageHeader {
    pub fn values(
        &self,
        model: &str,
        index: usize,
        res_id: i64,
        posted: &PostedMessage,
    ) -> FieldValues {
        let nonce = &self.nonce;
        let generated = format!("<{nonce}.{index}-crisol-{model}-{res_id}@crisol>");
        let message_id = posted
            .incoming
            .as_ref()
            .and_then(|sender| sender.message_id.clone())
            .unwrap_or(generated);
        let mut values = FieldValues::new()
            .with(Message::FIELD_MODEL, model)
            .with(Message::FIELD_RES_ID, res_id)
            .with(Message::FIELD_BODY, posted.body.as_str())
            .with(Message::FIELD_MESSAGE_TYPE, posted.message_type.as_str())
            .with(Message::FIELD_SUBTYPE_ID, self.subtypes[&posted.subtype])
            .with(Message::FIELD_IS_INTERNAL, posted.is_note())
            .with(Message::FIELD_DATE, Value::DateTime(Utc::now()))
            .with(Message::FIELD_MESSAGE_ID, message_id);
        if let Some(record_name) = self.record_names.get(&res_id) {
            values.insert(Message::FIELD_RECORD_NAME, Value::Text(record_name.clone()));
        }
        if let Some(subject) = &posted.subject {
            values.insert(Message::FIELD_SUBJECT, Value::Text(subject.clone()));
        }
        let author_id = match &posted.incoming {
            Some(sender) => sender.author_id,
            None => posted.author_id.or(self.author_id),
        };
        if let Some(author_id) = author_id {
            values.insert(Message::FIELD_AUTHOR_ID, Value::Integer(author_id));
        }
        if let Some(email_cc) = &posted.email_cc {
            values.insert(Message::FIELD_EMAIL_CC, Value::Text(email_cc.clone()));
        }
        if let Some(sender) = &posted.incoming {
            values.insert(
                Message::FIELD_EMAIL_FROM,
                Value::Text(sender.email_from.clone()),
            );
        } else if let Some(email_from) = &self.email_from
            && posted.author_id.is_none()
        {
            values.insert(Message::FIELD_EMAIL_FROM, Value::Text(email_from.clone()));
        }
        if !posted.partner_ids.is_empty() {
            values.insert(
                Message::FIELD_PARTNER_IDS,
                Value::Ids(posted.partner_ids.clone()),
            );
        }
        if let Some(activity_type_id) = posted.mail_activity_type_id {
            values.insert(
                Message::FIELD_MAIL_ACTIVITY_TYPE_ID,
                Value::Integer(activity_type_id),
            );
        }
        if !posted.tracking_values.is_empty() {
            values.insert(
                Message::FIELD_TRACKING_VALUE_IDS,
                Value::Children(posted.tracking_values.clone()),
            );
        }
        values
    }
}
