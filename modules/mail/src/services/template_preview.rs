use crisol_core::Value;
use crisol_module_base::models::{Partner, ReportAction};
use crisol_orm::{Attachment, Environment, OrmError};
use serde_json::{Value as Json, json};

use super::TemplateRendering;

pub struct TemplatePreview;

impl TemplatePreview {
    pub async fn render(
        environment: &mut Environment,
        template_id: i64,
        res_id: i64,
        language: Option<&str>,
    ) -> Result<Json, OrmError> {
        let rendered =
            TemplateRendering::render_in(environment, template_id, res_id, &Json::Null, language)
                .await?;
        let mut names = environment
            .display_names(Partner::NAME, &rendered.partner_ids)
            .await?;
        let partners: Vec<String> = rendered
            .partner_ids
            .iter()
            .filter_map(|id| names.remove(id))
            .collect();
        let mut attachments = Self::names(
            environment,
            Attachment::NAME,
            &rendered.attachment_ids,
            "name",
        )
        .await?;
        attachments.extend(
            Self::names(
                environment,
                ReportAction::NAME,
                &rendered.report_ids,
                "name",
            )
            .await?,
        );
        Ok(json!({
            "subject": rendered.field("subject").unwrap_or_default(),
            "email_from": rendered.field("email_from").unwrap_or_default(),
            "email_to": rendered.field("email_to").unwrap_or_default(),
            "email_cc": rendered.field("email_cc").unwrap_or_default(),
            "reply_to": rendered.field("reply_to").unwrap_or_default(),
            "partners": partners,
            "body": rendered.body.unwrap_or_default(),
            "attachments": attachments,
        }))
    }

    async fn names(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        field: &str,
    ) -> Result<Vec<String>, OrmError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(model, ids.to_vec())
                    .read(environment, &[field])
                    .await
            })
            .await?;
        Ok(rows
            .iter()
            .filter_map(|row| row.get(field).and_then(Value::as_text).map(str::to_owned))
            .collect())
    }
}
