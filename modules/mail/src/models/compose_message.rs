use chrono::{DateTime, Utc};
use crisol_core::FieldValues;
use crisol_core::typed::{Html, Many2many, Many2one};
use crisol_macros::{methods, model};
use crisol_module_base::models::Partner;
use crisol_module_base::services::ActionResponse;
use crisol_orm::{Attachment, Environment, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use super::MailTemplate;
use crate::services::{ComposerSending, TemplateRendering, TemplateReports, TemplateSaving};

#[model(
    name = "mail.compose.message",
    description = "Email composition wizard",
    transient
)]
pub struct ComposeMessage {
    pub id: i64,
    #[field(string = "Related Document Model", required)]
    pub model: String,
    #[field(
        string = "Related Document IDs",
        help = "JSON list of the records the message is posted on",
        text,
        required
    )]
    pub res_ids: String,
    #[field(string = "Use template", on_delete = "set_null")]
    pub template_id: Option<Many2one<MailTemplate>>,
    #[field(string = "Subject")]
    pub subject: Option<String>,
    #[field(string = "Contents")]
    pub body: Option<Html>,
    #[field(
        string = "Additional Contacts",
        relation = "mail_compose_message_res_partner_rel",
        column = "wizard_id",
        comodel_column = "partner_id"
    )]
    pub partner_ids: Many2many<Partner>,
    #[field(
        string = "Attachments",
        relation = "mail_compose_message_ir_attachments_rel",
        column = "wizard_id",
        comodel_column = "attachment_id"
    )]
    pub attachment_ids: Many2many<Attachment>,
    #[field(
        string = "Is a log",
        help = "Whether the message is an internal note (no email) or a message sent to the recipients"
    )]
    pub subtype_is_log: bool,
    #[field(string = "Cc", help = "Carbon copy recipients, separated by commas")]
    pub email_cc: Option<String>,
    #[field(
        string = "Scheduled Date",
        help = "In the future, the message is posted at this time instead of now"
    )]
    pub scheduled_date: Option<DateTime<Utc>>,
}

#[methods]
impl ComposeMessage {
    #[api(
        read,
        description = "Render a template for a record: subject, body and recipients"
    )]
    async fn render_template(
        environment: &mut Environment,
        _records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let template_id = arguments
            .get("template_id")
            .and_then(Json::as_i64)
            .unwrap_or_default();
        let res_id = arguments
            .get("res_id")
            .and_then(Json::as_i64)
            .unwrap_or_default();
        let rendered =
            TemplateRendering::render(environment, template_id, res_id, &Json::Null).await?;
        let mut attachment_ids = rendered.attachment_ids.clone();
        attachment_ids.extend(
            TemplateReports::attach(environment, &rendered.report_ids, &rendered.model, res_id)
                .await?,
        );
        let attachments = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Attachment::NAME, attachment_ids)
                    .read(environment, &["name", "mimetype"])
                    .await
            })
            .await?;
        let mut names = environment
            .display_names(Partner::NAME, &rendered.partner_ids)
            .await?;
        let partners: Vec<Json> = rendered
            .partner_ids
            .iter()
            .filter_map(|id| names.remove(id).map(|name| json!([id, name])))
            .collect();
        Ok(json!({
            "subject": rendered.field("subject").unwrap_or_default(),
            "body": rendered.body.unwrap_or_default(),
            "partners": partners,
            "attachments": attachments.iter().map(FieldValues::to_json).collect::<Vec<Json>>(),
        }))
    }

    #[api(
        write,
        description = "Post the message on its records and send it to the recipients"
    )]
    async fn action_send_mail(
        environment: &mut Environment,
        records: RecordSet,
        _arguments: Json,
    ) -> Result<Json, OrmError> {
        for wizard_id in records.ids() {
            ComposerSending::send(environment, *wizard_id).await?;
        }
        Ok(ActionResponse::CloseWindow.to_json())
    }

    #[api(
        write,
        description = "Keep the subject and body as a new template of the model"
    )]
    async fn action_save_as_template(
        environment: &mut Environment,
        records: RecordSet,
        _arguments: Json,
    ) -> Result<Json, OrmError> {
        let mut template_id = 0;
        for wizard_id in records.ids() {
            template_id = TemplateSaving::save(environment, *wizard_id).await?;
        }
        Ok(json!({ "template_id": template_id }))
    }
}
