use chrono::{DateTime, Utc};
use crisol_core::typed::Many2one;
use crisol_macros::{methods, model};
use crisol_module_base::models::Partner;
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use super::{Mail, Message};
use crate::services::{InboxFeed, InboxNotifications};

/// `mail.notification`: a message delivered to one contact, in the inbox
/// or by email, with its reading or sending state.
#[model(
    name = "mail.notification",
    unaudited,
    description = "Message Notifications",
    order = "id desc",
    rec_name = "res_partner_id"
)]
pub struct Notification {
    pub id: i64,
    #[field(string = "Author", on_delete = "set_null")]
    pub author_id: Option<Many2one<Partner>>,
    #[field(string = "Message", required, index, on_delete = "cascade")]
    pub mail_message_id: Many2one<Message>,
    #[field(
        string = "Mail",
        index,
        on_delete = "set_null",
        help = "Optional mail_mail ID. Used mainly to optimize searches."
    )]
    pub mail_mail_id: Option<Many2one<Mail>>,
    #[field(string = "Recipient", index, on_delete = "cascade")]
    pub res_partner_id: Option<Many2one<Partner>>,
    #[field(string = "Recipient email address", help = "Recipient email address")]
    pub mail_email_address: Option<String>,
    #[field(
        string = "Notification Type",
        selection = [("inbox", "Inbox"), ("email", "Email")],
        default = "inbox",
        required,
        index
    )]
    pub notification_type: String,
    #[field(
        string = "Status",
        selection = [
            ("ready", "Ready to Send"),
            ("process", "Processing"),
            ("pending", "Sent"),
            ("sent", "Delivered"),
            ("bounce", "Bounced"),
            ("exception", "Exception"),
            ("canceled", "Cancelled")
        ],
        default = "ready",
        index
    )]
    pub notification_status: String,
    #[field(string = "Is Read", index)]
    pub is_read: bool,
    #[field(string = "Read Date")]
    pub read_date: Option<DateTime<Utc>>,
    #[field(
        string = "Failure type",
        selection = [
            ("unknown", "Unknown error"),
            ("mail_email_invalid", "Invalid email address"),
            ("mail_email_missing", "Missing email address"),
            ("mail_smtp", "Connection failed (outgoing mail server problem)")
        ]
    )]
    pub failure_type: Option<String>,
    #[field(string = "Failure reason", text)]
    pub failure_reason: Option<String>,
}

#[methods]
impl Notification {
    /// Marks the user's inbox notifications as read (Odoo's
    /// `mail.message.set_message_done`).
    #[api(write)]
    async fn mark_as_read(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        InboxNotifications::mark_as_read(environment, records.ids()).await?;
        Ok(Json::Bool(true))
    }

    /// The user's inbox: `{"limit", "unread_only"}` →
    /// `{"unread", "notifications"}`, see `InboxFeed`.
    #[api(read)]
    async fn inbox_data(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        InboxFeed::of(environment, &arguments).await
    }
}
