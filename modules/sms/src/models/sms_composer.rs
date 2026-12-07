use crisol_core::typed::Many2one;
use crisol_macros::{methods, model};
use crisol_orm::{ComputeArguments, Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use super::SmsTemplate;
use crate::services::{SmsComposition, SmsRecipients};

/// `sms.composer`: the Send SMS dialog. On a record (`comment`) it sends
/// to the number of the record's field and logs the message in its
/// chatter; with numbers (`numbers`) it only sends. Odoo's mass mode
/// belongs to SMS marketing and is left out.
#[model(name = "sms.composer", description = "Send SMS Wizard", transient)]
pub struct SmsComposer {
    pub id: i64,
    #[field(
        string = "Composition Mode",
        selection = [("numbers", "Send to numbers"), ("comment", "Post on a document")],
        default = "comment",
        required
    )]
    pub composition_mode: String,
    #[field(string = "Document Model Name")]
    pub res_model: Option<String>,
    #[field(string = "Document ID")]
    pub res_id: Option<i64>,
    #[field(string = "Number Field")]
    pub number_field_name: Option<String>,
    #[field(
        string = "Recipients (Partners)",
        compute = "compute_recipient_single_description",
        depends = ["res_model", "res_id"]
    )]
    pub recipient_single_description: Option<String>,
    #[field(
        string = "Recipient Number",
        compute = "compute_recipient_single_number_itf",
        store,
        readonly = false,
        depends = ["res_model", "res_id", "number_field_name"]
    )]
    pub recipient_single_number_itf: Option<String>,
    #[field(
        string = "Is valid",
        compute = "compute_recipient_single_valid",
        depends = ["recipient_single_number_itf", "res_model", "res_id"]
    )]
    pub recipient_single_valid: bool,
    #[field(string = "Recipients (Numbers)")]
    pub numbers: Option<String>,
    #[field(string = "Use Template", on_delete = "set_null")]
    pub template_id: Option<Many2one<SmsTemplate>>,
    #[field(
        string = "Message",
        text,
        compute = "compute_body",
        store,
        readonly = false,
        depends = ["template_id", "res_model", "res_id"]
    )]
    pub body: Option<String>,
}

#[methods]
impl SmsComposer {
    /// Send: queues the message, logged on the record in `comment` mode.
    #[api(write)]
    async fn action_send_sms(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        SmsComposition::send(environment, records.ids()).await
    }

    #[api(private)]
    async fn compute_recipient_single_description(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let mut answer = Vec::new();
        for row in ComputeArguments::records(&arguments).to_vec() {
            answer.push(SmsRecipients::description(environment, &row).await?);
        }
        Ok(Json::Array(answer))
    }

    #[api(private)]
    async fn compute_recipient_single_number_itf(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let mut answer = Vec::new();
        for row in ComputeArguments::records(&arguments).to_vec() {
            answer.push(SmsRecipients::number(environment, &row).await?);
        }
        Ok(Json::Array(answer))
    }

    #[api(private)]
    async fn compute_recipient_single_valid(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let mut answer = Vec::new();
        for row in ComputeArguments::records(&arguments).to_vec() {
            answer.push(Json::Bool(SmsRecipients::valid(environment, &row).await?));
        }
        Ok(Json::Array(answer))
    }

    #[api(private)]
    async fn compute_body(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let mut answer = Vec::new();
        for row in ComputeArguments::records(&arguments).to_vec() {
            answer.push(SmsComposition::body(environment, &row).await?);
        }
        Ok(Json::Array(answer))
    }
}
