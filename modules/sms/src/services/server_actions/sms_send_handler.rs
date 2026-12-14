use crisol_core::{BoxFuture, FieldValues, Value};
use crisol_module_base::services::ServerActionHandler;
use crisol_module_mail::services::{
    EmailLayout, MessagePoster, PostedMessage, QwebTemplateRenderer,
};
use crisol_module_phone_validation::services::PhoneBlacklistEntries;
use crisol_orm::{Environment, OrmError};
use serde_json::{Value as Json, json};

use crate::models::SmsTemplate;
use crate::services::{SmsPoster, SmsRecipient, SmsRecipients, SmsSendingLimit};

pub struct SmsSendHandler;

impl SmsSendHandler {
    const WITH_NOTE: &'static str = "comment";
    const NOTE_ONLY: &'static str = "note";

    async fn send(
        environment: &mut Environment,
        action: &FieldValues,
        model: &str,
        ids: &[i64],
    ) -> Result<Option<Json>, OrmError> {
        let Some(template_id) = action.get("sms_template_id").and_then(Value::as_integer) else {
            return Ok(None);
        };
        let method = action
            .get("sms_method")
            .and_then(Value::as_text)
            .unwrap_or_default()
            .to_owned();
        let body = Self::template_body(environment, template_id).await?;
        if method != Self::NOTE_ONLY {
            SmsSendingLimit::ensure(environment, ids.len()).await?;
        }
        for id in ids {
            let text =
                QwebTemplateRenderer::render(environment, &body, model, *id, &json!({}), false)
                    .await?;
            if method == Self::NOTE_ONLY {
                let note = format!(
                    "<p>{}</p>",
                    EmailLayout::escape(&text).replace('\n', "<br>")
                );
                MessagePoster::post(environment, model, *id, &PostedMessage::note(&note)).await?;
                continue;
            }
            let number =
                SmsRecipients::number(environment, &json!({ "res_model": model, "res_id": id }))
                    .await?
                    .as_str()
                    .map(str::to_owned);
            if let Some(number) = &number
                && PhoneBlacklistEntries::is_blacklisted(environment, number).await?
            {
                continue;
            }
            let country = SmsRecipients::country(environment, model, *id).await?;
            if method == Self::WITH_NOTE {
                let recipient = SmsRecipient {
                    partner_id: SmsRecipients::partner(environment, model, *id).await?,
                    number,
                };
                SmsPoster::post(environment, model, *id, &text, &[recipient], &country).await?;
            } else if let Some(number) = number {
                SmsPoster::send_to_numbers(environment, &text, &[number], &country).await?;
            }
        }
        Ok(None)
    }

    async fn template_body(
        environment: &mut Environment,
        template_id: i64,
    ) -> Result<String, OrmError> {
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(SmsTemplate::NAME, vec![template_id])
                    .read(environment, &["body"])
                    .await
            })
            .await?;
        Ok(rows
            .first()
            .and_then(|row| row.get("body"))
            .and_then(Value::as_text)
            .unwrap_or_default()
            .to_owned())
    }
}

impl ServerActionHandler for SmsSendHandler {
    fn state(&self) -> &'static str {
        "sms"
    }

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        action: &'a FieldValues,
        model: &'a str,
        ids: &'a [i64],
    ) -> BoxFuture<'a, Result<Option<Json>, OrmError>> {
        Box::pin(Self::send(environment, action, model, ids))
    }
}
