use crisol_core::{CrisolError, FieldValues, Value};
use crisol_orm::{Environment, OrmError};
use serde_json::Value as Json;

use super::{CurrentPartner, QwebTemplateRenderer};

/// Queues the email of a `mail.template` for one record (Odoo's
/// `send_mail`): its texts rendered for the record in the language the
/// template names, its recipients, and a `mail.mail` that the queue sends.
pub struct TemplateMailer;

impl TemplateMailer {
    pub const MODEL: &'static str = "mail.template";
    pub const MAIL_MODEL: &'static str = "mail.mail";
    pub const OUTGOING_EMAIL: &'static str = "email_outgoing";
    pub const TEXT_FIELDS: [&'static str; 6] = [
        "subject",
        "email_from",
        "email_to",
        "email_cc",
        "reply_to",
        "partner_to",
    ];

    pub async fn send_mail(
        environment: &mut Environment,
        template_id: i64,
        res_id: i64,
        context: &Json,
    ) -> Result<i64, OrmError> {
        let template = Self::read(environment, template_id, None).await?;
        let model = template
            .get("model")
            .and_then(Value::as_text)
            .ok_or_else(|| CrisolError::Validation("The template has no model.".to_owned()))?
            .to_owned();
        let language = match template.get("lang").and_then(Value::as_text) {
            Some(expression) if !expression.trim().is_empty() => {
                Some(Self::render(environment, expression, &model, res_id, context, false).await?)
            }
            _ => None,
        };
        let template = match language.as_deref().filter(|language| !language.is_empty()) {
            Some(language) => Self::read(environment, template_id, Some(language)).await?,
            None => template,
        };
        let mut mail = FieldValues::new()
            .with("model", model.as_str())
            .with("res_id", res_id)
            .with("message_type", Self::OUTGOING_EMAIL)
            .with(
                "auto_delete",
                template.get("auto_delete") == Some(&Value::Boolean(true)),
            );
        if let Some(body) = template.get("body_html").and_then(Value::as_text) {
            let body = Self::render(environment, body, &model, res_id, context, true).await?;
            mail.insert("body_html", Value::Text(body.clone()));
            mail.insert("body", Value::Text(body));
        }
        for field in Self::TEXT_FIELDS {
            let Some(text) = template.get(field).and_then(Value::as_text) else {
                continue;
            };
            let rendered = Self::render(environment, text, &model, res_id, context, false).await?;
            if rendered.trim().is_empty() {
                continue;
            }
            if field == "partner_to" {
                let partner_ids: Vec<i64> = rendered
                    .split(',')
                    .filter_map(|id| id.trim().parse().ok())
                    .collect();
                mail.insert("recipient_ids", Value::Ids(partner_ids));
            } else {
                mail.insert(field, Value::Text(rendered));
            }
        }
        if let Some(author_id) = CurrentPartner::of(environment).await? {
            mail.insert("author_id", Value::Integer(author_id));
        }
        if let Some(server_id) = template.get("mail_server_id").and_then(Value::as_integer) {
            mail.insert("mail_server_id", Value::Integer(server_id));
        }
        if let Some(name) = environment
            .display_names(&model, &[res_id])
            .await?
            .remove(&res_id)
        {
            mail.insert("record_name", Value::Text(name));
        }
        let created = environment
            .as_superuser(async |environment| {
                environment.create(Self::MAIL_MODEL, vec![mail]).await
            })
            .await;
        Ok(created?.ids()[0])
    }

    async fn render(
        environment: &mut Environment,
        text: &str,
        model: &str,
        res_id: i64,
        context: &Json,
        escape: bool,
    ) -> Result<String, OrmError> {
        QwebTemplateRenderer::render(environment, text, model, res_id, context, escape).await
    }

    /// The template's fields, in a language when given.
    async fn read(
        environment: &mut Environment,
        template_id: i64,
        language: Option<&str>,
    ) -> Result<FieldValues, OrmError> {
        let previous = environment.language().to_owned();
        if let Some(language) = language {
            environment.set_language(language);
        }
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Self::MODEL, vec![template_id])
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
                        ],
                    )
                    .await
            })
            .await;
        environment.set_language(&previous);
        rows?.into_iter().next().ok_or_else(|| {
            CrisolError::Validation(format!("Template {template_id} not found.")).into()
        })
    }
}
