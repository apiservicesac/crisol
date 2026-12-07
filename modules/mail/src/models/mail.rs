use chrono::{DateTime, Utc};
use crisol_core::typed::{Many2many, Many2one};
use crisol_macros::{methods, model};
use crisol_module_base::models::Partner;
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use super::Message;
use crate::services::MailQueue;

/// `mail.mail`: an outgoing email, queued until the mail queue's
/// scheduled action sends it (`mail.ir_cron_mail_scheduler_action`). Like
/// Odoo, it is a message (delegation to `mail.message`) with its addresses
/// and sending state. Temporary failures are retried a few times.
#[model(
    name = "mail.mail",
    unaudited,
    description = "Outgoing Mails",
    order = "id desc",
    rec_name = "subject",
    inherits = "mail.message:mail_message_id"
)]
pub struct Mail {
    pub id: i64,
    #[field(string = "Message", required, index, on_delete = "cascade")]
    pub mail_message_id: Many2one<Message>,
    #[field(string = "Text Contents", text, help = "Rich-text/HTML message")]
    pub body_html: Option<String>,
    #[field(string = "To", text, help = "Message recipients (emails)")]
    pub email_to: Option<String>,
    #[field(string = "Cc", help = "Carbon copy message recipients")]
    pub email_cc: Option<String>,
    #[field(
        string = "To (Partners)",
        relation = "mail_mail_res_partner_rel",
        column = "mail_mail_id",
        comodel_column = "res_partner_id"
    )]
    pub recipient_ids: Many2many<Partner>,
    #[field(
        string = "Status",
        selection = [
            ("outgoing", "Outgoing"),
            ("sent", "Sent"),
            ("received", "Received"),
            ("exception", "Delivery Failed"),
            ("cancel", "Cancelled")
        ],
        default = "outgoing",
        required,
        index,
        readonly
    )]
    pub state: String,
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
    #[field(
        string = "Failure Reason",
        text,
        readonly,
        help = "Failure reason. This is usually the exception thrown by the email server, stored to ease the debugging of mailing issues."
    )]
    pub failure_reason: Option<String>,
    #[field(
        string = "Auto Delete",
        help = "This option permanently removes any track of email after it's been sent, including from the Technical menu in the Settings, in order to preserve storage space of your Crisol database."
    )]
    pub auto_delete: bool,
    #[field(
        string = "Scheduled Send Date",
        index,
        help = "If set, the queue manager will send the email after the date. If not set, the email will be send as soon as possible. Unless a timezone is specified, it is considered as being in UTC timezone."
    )]
    pub scheduled_date: Option<DateTime<Utc>>,
    #[field(
        string = "Notification Email",
        help = "Mail has been created to notify people of an existing mail.message"
    )]
    pub is_notification: bool,
    #[field(
        string = "Retries",
        readonly,
        default = 0,
        help = "Temporary failures so far; the mail is retried later until it reaches the limit."
    )]
    pub retry_count: i64,
}

#[methods]
impl Mail {
    /// Send Now: sends the outgoing emails at once.
    #[api(write)]
    async fn send(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        MailQueue::send(environment, records.ids()).await?;
        Ok(Json::Bool(true))
    }

    /// Retry: queues failed or cancelled emails again.
    #[api(write)]
    async fn mark_outgoing(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        MailQueue::requeue(environment, records.ids()).await?;
        Ok(Json::Bool(true))
    }

    /// Cancel: the queue no longer sends them.
    #[api(write)]
    async fn cancel(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        MailQueue::cancel(environment, records.ids()).await?;
        Ok(Json::Bool(true))
    }
}
