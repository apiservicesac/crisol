use crisol_core::{CrisolError, ExternalIdentifier, FieldValues};
use crisol_orm::OrmError;
use serde_json::Value as Json;

use super::IncomingSender;

#[derive(Debug, Clone, PartialEq)]
pub struct PostedMessage {
    pub body: String,
    pub subject: Option<String>,
    pub message_type: String,
    pub subtype: ExternalIdentifier,
    pub partner_ids: Vec<i64>,
    pub attachment_ids: Vec<i64>,
    pub mail_activity_type_id: Option<i64>,
    pub tracking_values: Vec<FieldValues>,
    pub notify_followers: bool,
    pub email_cc: Option<String>,
    pub author_id: Option<i64>,
    pub incoming: Option<IncomingSender>,
}

impl PostedMessage {
    pub const COMMENT: &'static str = "comment";
    pub const EMAIL: &'static str = "email";
    pub const NOTIFICATION: &'static str = "notification";
    pub const USER_NOTIFICATION: &'static str = "user_notification";
    pub const DISCUSSION_SUBTYPE: ExternalIdentifier =
        ExternalIdentifier::from_static("mail.mt_comment");
    pub const NOTE_SUBTYPE: ExternalIdentifier = ExternalIdentifier::from_static("mail.mt_note");
    pub const ACTIVITIES_SUBTYPE: ExternalIdentifier =
        ExternalIdentifier::from_static("mail.mt_activities");
    pub const MESSAGE_TYPES: [&'static str; 3] =
        [Self::COMMENT, Self::NOTIFICATION, "auto_comment"];

    pub fn new(body: &str, subtype: ExternalIdentifier) -> Self {
        Self {
            body: body.to_owned(),
            subject: None,
            message_type: Self::COMMENT.to_owned(),
            subtype,
            partner_ids: Vec::new(),
            attachment_ids: Vec::new(),
            mail_activity_type_id: None,
            tracking_values: Vec::new(),
            notify_followers: true,
            email_cc: None,
            author_id: None,
            incoming: None,
        }
    }

    pub fn note(body: &str) -> Self {
        Self::new(body, Self::NOTE_SUBTYPE)
    }

    pub fn message_type(mut self, message_type: &str) -> Self {
        self.message_type = message_type.to_owned();
        self
    }

    pub fn activity_type(mut self, activity_type_id: Option<i64>) -> Self {
        self.mail_activity_type_id = activity_type_id;
        self
    }

    pub fn tracking(mut self, tracking_values: Vec<FieldValues>) -> Self {
        self.tracking_values = tracking_values;
        self
    }

    pub fn to_partners_only(mut self, partner_ids: Vec<i64>) -> Self {
        self.partner_ids = partner_ids;
        self.notify_followers = false;
        self
    }

    pub fn email_cc(mut self, email_cc: Option<String>) -> Self {
        self.email_cc = email_cc.filter(|email_cc| !email_cc.trim().is_empty());
        self
    }

    pub fn incoming(mut self, sender: IncomingSender) -> Self {
        self.message_type = Self::EMAIL.to_owned();
        self.incoming = Some(sender);
        self
    }

    pub fn author(mut self, author_id: Option<i64>) -> Self {
        self.author_id = author_id;
        self
    }

    pub fn partners(mut self, partner_ids: Vec<i64>) -> Self {
        self.partner_ids = partner_ids;
        self
    }

    pub fn from_arguments(arguments: &Json) -> Result<Self, OrmError> {
        let text = |key: &str| arguments.get(key).and_then(Json::as_str).map(str::to_owned);
        let ids = |key: &str| -> Vec<i64> {
            arguments
                .get(key)
                .and_then(Json::as_array)
                .map(|values| values.iter().filter_map(Json::as_i64).collect())
                .unwrap_or_default()
        };
        let requested = text("subtype_xmlid");
        let subtype = match &requested {
            None => Self::NOTE_SUBTYPE,
            Some(requested) => [Self::DISCUSSION_SUBTYPE, Self::NOTE_SUBTYPE]
                .into_iter()
                .find(|subtype| *subtype == **requested)
                .ok_or_else(|| {
                    CrisolError::Validation(format!(
                        "Messages are posted with `{}` or `{}`, not `{requested}`.",
                        Self::DISCUSSION_SUBTYPE,
                        Self::NOTE_SUBTYPE
                    ))
                })?,
        };
        let message_type = text("message_type").unwrap_or_else(|| Self::COMMENT.to_owned());
        if !Self::MESSAGE_TYPES.contains(&message_type.as_str()) {
            return Err(CrisolError::Validation(format!(
                "Unsupported message type `{message_type}`."
            ))
            .into());
        }
        let body = text("body").unwrap_or_default();
        let attachment_ids = ids("attachment_ids");
        if body.trim().is_empty() && attachment_ids.is_empty() {
            return Err(CrisolError::UserError("The message is empty.".to_owned()).into());
        }
        Ok(Self {
            body,
            subject: text("subject"),
            message_type,
            subtype,
            partner_ids: ids("partner_ids"),
            attachment_ids,
            mail_activity_type_id: None,
            tracking_values: Vec::new(),
            notify_followers: true,
            email_cc: None,
            author_id: None,
            incoming: None,
        })
    }

    pub fn is_note(&self) -> bool {
        self.subtype == Self::NOTE_SUBTYPE
    }
}
