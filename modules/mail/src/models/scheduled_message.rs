use chrono::{DateTime, Utc};
use crisol_core::typed::{Html, Many2many, Many2one};
use crisol_macros::{methods, model};
use crisol_module_base::models::Partner;
use crisol_orm::{Attachment, Environment, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use crate::services::ScheduledMessages;

#[model(
    name = "mail.scheduled.message",
    description = "Scheduled Message",
    order = "scheduled_date, id"
)]
pub struct ScheduledMessage {
    pub id: i64,
    #[field(string = "Subject")]
    pub subject: Option<String>,
    #[field(string = "Contents")]
    pub body: Option<Html>,
    #[field(string = "Related Document Model", required, index)]
    pub model: String,
    #[field(string = "Related Document Id", required, index, model_field = "model")]
    pub res_id: i64,
    #[field(string = "Author", on_delete = "set_null")]
    pub author_id: Option<Many2one<Partner>>,
    #[field(
        string = "Recipients",
        relation = "mail_scheduled_message_res_partner_rel",
        column = "scheduled_message_id",
        comodel_column = "partner_id"
    )]
    pub partner_ids: Many2many<Partner>,
    #[field(
        string = "Attachments",
        relation = "mail_scheduled_message_ir_attachment_rel",
        column = "scheduled_message_id",
        comodel_column = "attachment_id"
    )]
    pub attachment_ids: Many2many<Attachment>,
    #[field(string = "Cc", help = "Carbon copy recipients of the email")]
    pub email_cc: Option<String>,
    #[field(
        string = "Is a note",
        help = "An internal note, posted without notifying anyone"
    )]
    pub is_note: bool,
    #[field(string = "Scheduled Date", required, index)]
    pub scheduled_date: DateTime<Utc>,
}

#[methods]
impl ScheduledMessage {
    #[api(write, description = "Post the scheduled message now")]
    async fn post_message(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        ScheduledMessages::post(environment, records.ids()).await?;
        Ok(json!(true))
    }
}
