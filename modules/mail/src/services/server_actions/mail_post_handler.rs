use crisol_core::{BoxFuture, FieldValues, Value};
use crisol_orm::{Environment, OrmError};
use serde_json::{Value as Json, json};

use crate::models::MailTemplate;
use crate::services::{MessagePoster, PostedMessage, QwebTemplateRenderer, TemplateMailer};
use crisol_module_base::services::ServerActionHandler;

pub struct MailPostHandler;

impl MailPostHandler {
    const EMAIL: &'static str = "email";
    const NOTE: &'static str = "note";

    async fn post(
        environment: &mut Environment,
        action: &FieldValues,
        model: &str,
        ids: &[i64],
    ) -> Result<Option<Json>, OrmError> {
        let Some(template_id) = action.get("template_id").and_then(Value::as_integer) else {
            return Ok(None);
        };
        let method = action
            .get("mail_post_method")
            .and_then(Value::as_text)
            .unwrap_or(Self::EMAIL);
        if method == Self::EMAIL {
            for id in ids {
                TemplateMailer::send_mail(environment, template_id, *id, &json!({})).await?;
            }
            return Ok(None);
        }
        let template = environment
            .as_superuser(async |environment| {
                environment
                    .browse(MailTemplate::NAME, vec![template_id])
                    .read(environment, &["subject", "body_html"])
                    .await
            })
            .await?;
        let Some(template) = template.first() else {
            return Ok(None);
        };
        let subtype = if method == Self::NOTE {
            PostedMessage::NOTE_SUBTYPE
        } else {
            PostedMessage::DISCUSSION_SUBTYPE
        };
        let body = template
            .get("body_html")
            .and_then(Value::as_text)
            .unwrap_or_default();
        let subject = template.get("subject").and_then(Value::as_text);
        let mut messages = Vec::with_capacity(ids.len());
        for id in ids {
            let rendered =
                QwebTemplateRenderer::render(environment, body, model, *id, &json!({}), true)
                    .await?;
            let mut posted = PostedMessage::new(&rendered, subtype.clone());
            if let Some(subject) = subject {
                posted.subject = Some(
                    QwebTemplateRenderer::render(
                        environment,
                        subject,
                        model,
                        *id,
                        &json!({}),
                        false,
                    )
                    .await?,
                );
            }
            messages.push((*id, posted));
        }
        MessagePoster::post_many(environment, model, &messages).await?;
        Ok(None)
    }
}

impl ServerActionHandler for MailPostHandler {
    fn state(&self) -> &'static str {
        "mail_post"
    }

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        action: &'a FieldValues,
        model: &'a str,
        ids: &'a [i64],
    ) -> BoxFuture<'a, Result<Option<Json>, OrmError>> {
        Box::pin(Self::post(environment, action, model, ids))
    }
}
