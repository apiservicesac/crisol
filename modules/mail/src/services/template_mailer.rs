use crisol_core::{FieldValues, Value};
use crisol_orm::{Environment, OrmError};
use serde_json::Value as Json;

use super::{CurrentPartner, TemplateRendering, TemplateReports};
use crate::models::Mail;

pub struct TemplateMailer;

impl TemplateMailer {
    pub const OUTGOING_EMAIL: &'static str = "email_outgoing";

    pub async fn send_mail(
        environment: &mut Environment,
        template_id: i64,
        res_id: i64,
        context: &Json,
    ) -> Result<i64, OrmError> {
        let rendered = TemplateRendering::render(environment, template_id, res_id, context).await?;
        let model = rendered.model.as_str();
        let mut mail = FieldValues::new()
            .with("model", model)
            .with("res_id", res_id)
            .with("message_type", Self::OUTGOING_EMAIL)
            .with("auto_delete", rendered.auto_delete);
        if let Some(body) = &rendered.body {
            mail.insert("body_html", Value::Text(body.clone()));
            mail.insert("body", Value::Text(body.clone()));
        }
        for (field, text) in &rendered.fields {
            mail.insert(field, Value::Text(text.clone()));
        }
        let mut attachment_ids = rendered.attachment_ids.clone();
        attachment_ids.extend(
            TemplateReports::attach(environment, &rendered.report_ids, model, res_id).await?,
        );
        if !attachment_ids.is_empty() {
            mail.insert("attachment_ids", Value::Ids(attachment_ids));
        }
        if !rendered.partner_ids.is_empty() {
            mail.insert("recipient_ids", Value::Ids(rendered.partner_ids.clone()));
        }
        if let Some(author_id) = CurrentPartner::of(environment).await? {
            mail.insert("author_id", Value::Integer(author_id));
        }
        if let Some(server_id) = rendered.mail_server_id {
            mail.insert("mail_server_id", Value::Integer(server_id));
        }
        if let Some(name) = environment
            .display_names(model, &[res_id])
            .await?
            .remove(&res_id)
        {
            mail.insert("record_name", Value::Text(name));
        }
        let created = environment
            .as_superuser(async |environment| environment.create(Mail::NAME, vec![mail]).await)
            .await;
        Ok(created?.ids()[0])
    }
}
