use crisol_core::{CrisolError, FieldValues, Value};
use crisol_orm::{Environment, OrmError};
use serde_json::Value as Json;

use super::{QwebTemplateRenderer, RenderedTemplate};
use crate::models::MailTemplate;

pub struct TemplateRendering;

impl TemplateRendering {
    pub const TEXT_FIELDS: [&'static str; 5] =
        ["subject", "email_from", "email_to", "email_cc", "reply_to"];
    const PARTNER_FIELD: &'static str = "partner_to";

    pub async fn render(
        environment: &mut Environment,
        template_id: i64,
        res_id: i64,
        context: &Json,
    ) -> Result<RenderedTemplate, OrmError> {
        Self::render_in(environment, template_id, res_id, context, None).await
    }

    pub async fn render_in(
        environment: &mut Environment,
        template_id: i64,
        res_id: i64,
        context: &Json,
        forced_language: Option<&str>,
    ) -> Result<RenderedTemplate, OrmError> {
        let template = Self::read(environment, template_id, forced_language).await?;
        let model = template
            .get("model")
            .and_then(Value::as_text)
            .ok_or_else(|| CrisolError::Validation("The template has no model.".to_owned()))?
            .to_owned();
        let language = match template.get("lang").and_then(Value::as_text) {
            _ if forced_language.is_some() => None,
            Some(expression) if !expression.trim().is_empty() => Some(
                QwebTemplateRenderer::render(
                    environment,
                    expression,
                    &model,
                    res_id,
                    context,
                    false,
                )
                .await?,
            ),
            _ => None,
        };
        let template = match language.as_deref().filter(|language| !language.is_empty()) {
            Some(language) => Self::read(environment, template_id, Some(language)).await?,
            None => template,
        };
        let mut rendered = RenderedTemplate {
            model: model.clone(),
            auto_delete: template.get("auto_delete") == Some(&Value::Boolean(true)),
            mail_server_id: template.get("mail_server_id").and_then(Value::as_integer),
            attachment_ids: Self::ids(&template, "attachment_ids"),
            report_ids: Self::ids(&template, "report_template_ids"),
            ..RenderedTemplate::default()
        };
        if let Some(body) = template.get("body_html").and_then(Value::as_text) {
            rendered.body = Some(
                QwebTemplateRenderer::render(environment, body, &model, res_id, context, true)
                    .await?,
            );
        }
        for field in Self::TEXT_FIELDS {
            let Some(text) = template.get(field).and_then(Value::as_text) else {
                continue;
            };
            let text =
                QwebTemplateRenderer::render(environment, text, &model, res_id, context, false)
                    .await?;
            if !text.trim().is_empty() {
                rendered.fields.push((field, text));
            }
        }
        if let Some(text) = template.get(Self::PARTNER_FIELD).and_then(Value::as_text) {
            let text =
                QwebTemplateRenderer::render(environment, text, &model, res_id, context, false)
                    .await?;
            rendered.partner_ids = text
                .split(',')
                .filter_map(|id| id.trim().parse().ok())
                .collect();
        }
        Ok(rendered)
    }

    fn ids(template: &FieldValues, field: &str) -> Vec<i64> {
        match template.get(field) {
            Some(Value::Ids(ids)) => ids.clone(),
            _ => Vec::new(),
        }
    }

    async fn read(
        environment: &mut Environment,
        template_id: i64,
        language: Option<&str>,
    ) -> Result<FieldValues, OrmError> {
        let previous = environment.context().language().to_owned();
        if let Some(language) = language {
            environment.context_mut().set_language(language);
        }
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(MailTemplate::NAME, vec![template_id])
                    .read(
                        environment,
                        &[
                            "model",
                            "lang",
                            "subject",
                            "body_html",
                            "email_from",
                            "email_to",
                            "email_cc",
                            "reply_to",
                            "partner_to",
                            "auto_delete",
                            "mail_server_id",
                            "attachment_ids",
                            "report_template_ids",
                        ],
                    )
                    .await
            })
            .await;
        environment.context_mut().set_language(&previous);
        rows?
            .into_iter()
            .next()
            .ok_or_else(|| OrmError::missing(format!("Template {template_id} not found.")))
    }
}
