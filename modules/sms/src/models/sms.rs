use chrono::{DateTime, Utc};
use crisol_core::typed::Many2one;
use crisol_macros::{methods, model};
use crisol_module_base::models::Partner;
use crisol_module_mail::models::Message;
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use crate::services::SmsQueue;

/// `sms.sms`: an outgoing text message, queued until the gateway takes it
/// (Odoo's states; without delivery reports a message the gateway accepted
/// stays "Sent"). Sent messages are marked for deletion, as in Odoo: their
/// notification keeps what happened.
#[model(
    name = "sms.sms",
    unaudited,
    description = "Outgoing SMS",
    order = "id desc",
    rec_name = "number"
)]
pub struct Sms {
    pub id: i64,
    #[field(string = "Number")]
    pub number: Option<String>,
    #[field(text)]
    pub body: Option<String>,
    #[field(string = "Customer", on_delete = "set_null")]
    pub partner_id: Option<Many2one<Partner>>,
    #[field(string = "Mail Message", index, on_delete = "set_null")]
    pub mail_message_id: Option<Many2one<Message>>,
    #[field(
        string = "SMS Status",
        selection = [
            ("outgoing", "In Queue"),
            ("process", "Processing"),
            ("pending", "Sent"),
            ("sent", "Delivered"),
            ("error", "Error"),
            ("canceled", "Cancelled")
        ],
        default = "outgoing",
        required,
        readonly
    )]
    pub state: String,
    #[field(
        string = "Failure Type",
        selection = [
            ("unknown", "Unknown error"),
            ("sms_number_missing", "Missing Number"),
            ("sms_number_format", "Wrong Number Format"),
            ("sms_country_not_supported", "Country Not Supported"),
            ("sms_server", "Server Error"),
            ("sms_acc", "Unregistered Account")
        ]
    )]
    pub failure_type: Option<String>,
    #[field(string = "Failure Reason", text, readonly)]
    pub failure_reason: Option<String>,
    #[field(
        string = "Marked for deletion",
        help = "Will automatically be deleted, while notifications will not be deleted in any case."
    )]
    pub to_delete: bool,
    #[field(
        string = "Retries",
        help = "Temporary failures of the gateway so far; the message is retried later until it reaches the limit.",
        readonly
    )]
    pub retry_count: i64,
    #[field(
        string = "Scheduled Send Date",
        help = "Not sent before this moment (set when a temporary failure is retried later)."
    )]
    pub scheduled_date: Option<DateTime<Utc>>,
}

#[methods]
impl Sms {
    /// Send Now: sends the queued messages at once.
    #[api(write)]
    async fn send(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        SmsQueue::send(environment, records.ids()).await?;
        Ok(Json::Bool(true))
    }

    /// Retry: failed or cancelled messages go back to the queue.
    #[api(write)]
    async fn action_set_outgoing(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        SmsQueue::requeue(environment, records.ids()).await?;
        Ok(Json::Bool(true))
    }

    /// Cancel: queued or failed messages are not sent.
    #[api(write)]
    async fn action_set_canceled(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        SmsQueue::cancel(environment, records.ids()).await?;
        Ok(Json::Bool(true))
    }
}
