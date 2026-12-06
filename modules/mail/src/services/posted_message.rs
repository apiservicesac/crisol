use crisol_core::{CrisolError, FieldValues};
use crisol_orm::OrmError;
use serde_json::Value as Json;

/// What `message_post` was asked to post.
#[derive(Debug, Clone, PartialEq)]
pub struct PostedMessage {
    pub body: String,
    pub subject: Option<String>,
    pub message_type: String,
    /// `mail.mt_comment` (Send message) or `mail.mt_note` (Log note).
    pub subtype_xmlid: String,
    /// Mentioned or explicit recipients, notified whatever they follow.
    pub partner_ids: Vec<i64>,
    pub attachment_ids: Vec<i64>,
    pub mail_activity_type_id: Option<i64>,
    /// `mail.tracking.value` rows of the changes the message logs.
    pub tracking_values: Vec<FieldValues>,
    /// Followers are told too (false for messages to given people only).
    pub notify_followers: bool,
}

impl PostedMessage {
    pub const COMMENT: &'static str = "comment";
    pub const NOTIFICATION: &'static str = "notification";
    pub const USER_NOTIFICATION: &'static str = "user_notification";
    pub const DISCUSSION_SUBTYPE: &'static str = "mail.mt_comment";
    pub const NOTE_SUBTYPE: &'static str = "mail.mt_note";
    pub const ACTIVITIES_SUBTYPE: &'static str = "mail.mt_activities";
    pub const MESSAGE_TYPES: [&'static str; 3] =
        [Self::COMMENT, Self::NOTIFICATION, "auto_comment"];

    pub fn new(body: &str, subtype_xmlid: &str) -> Self {
        Self {
            body: body.to_owned(),
            subject: None,
            message_type: Self::COMMENT.to_owned(),
            subtype_xmlid: subtype_xmlid.to_owned(),
            partner_ids: Vec::new(),
            attachment_ids: Vec::new(),
            mail_activity_type_id: None,
            tracking_values: Vec::new(),
            notify_followers: true,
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

    /// Tells only the given partners, not the followers.
    pub fn to_partners_only(mut self, partner_ids: Vec<i64>) -> Self {
        self.partner_ids = partner_ids;
        self.notify_followers = false;
        self
    }

    pub fn partners(mut self, partner_ids: Vec<i64>) -> Self {
        self.partner_ids = partner_ids;
        self
    }

    /// The arguments of the API's `message_post`; a client may post
    /// comments and notes only.
    pub fn from_arguments(arguments: &Json) -> Result<Self, OrmError> {
        let text = |key: &str| arguments.get(key).and_then(Json::as_str).map(str::to_owned);
        let ids = |key: &str| -> Vec<i64> {
            arguments
                .get(key)
                .and_then(Json::as_array)
                .map(|values| values.iter().filter_map(Json::as_i64).collect())
                .unwrap_or_default()
        };
        let subtype_xmlid = text("subtype_xmlid").unwrap_or_else(|| Self::NOTE_SUBTYPE.to_owned());
        if subtype_xmlid != Self::DISCUSSION_SUBTYPE && subtype_xmlid != Self::NOTE_SUBTYPE {
            return Err(CrisolError::Validation(format!(
                "Messages are posted with `{}` or `{}`, not `{subtype_xmlid}`.",
                Self::DISCUSSION_SUBTYPE,
                Self::NOTE_SUBTYPE
            ))
            .into());
        }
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
            return Err(CrisolError::Validation("The message is empty.".to_owned()).into());
        }
        Ok(Self {
            body,
            subject: text("subject"),
            message_type,
            subtype_xmlid,
            partner_ids: ids("partner_ids"),
            attachment_ids,
            mail_activity_type_id: None,
            tracking_values: Vec::new(),
            notify_followers: true,
        })
    }

    pub fn is_note(&self) -> bool {
        self.subtype_xmlid == Self::NOTE_SUBTYPE
    }
}
