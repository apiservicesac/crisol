use crate::SmsModule;
use crisol_core::{CodeTerm, Value};
use crisol_module_base::services::{ActionResponse, DisplayNotification};
use crisol_module_mail::services::QwebTemplateRenderer;
use crisol_module_phone_validation::services::PhoneCountries;
use crisol_orm::{Environment, Operation, OrmError};
use serde_json::{Value as Json, json};

use super::{SmsPoster, SmsRecipient, SmsRecipients, SmsSendingLimit};
use crate::models::{SmsComposer, SmsTemplate};

pub struct SmsComposition;

impl SmsComposition {
    pub const COMMENT: &'static str = "comment";
    pub const EMPTY_BODY: CodeTerm =
        CodeTerm::new(SmsModule::NAME, "The message is empty.", file!());
    pub const NO_RECIPIENT: CodeTerm = CodeTerm::new(
        SmsModule::NAME,
        "There is no number to send the SMS to.",
        file!(),
    );
    pub const QUEUED: CodeTerm = CodeTerm::new(SmsModule::NAME, "SMS queued for sending.", file!());
    pub const DIALOG_TITLE: CodeTerm = CodeTerm::new(SmsModule::NAME, "Send SMS", file!());
    pub const MESSAGES: [CodeTerm; 4] = [
        Self::EMPTY_BODY,
        Self::NO_RECIPIENT,
        Self::QUEUED,
        Self::DIALOG_TITLE,
    ];

    pub async fn body(environment: &mut Environment, composer: &Json) -> Result<Json, OrmError> {
        let Some(template_id) = composer.get("template_id").and_then(Json::as_i64) else {
            return Ok(composer.get("body").cloned().unwrap_or(Json::Bool(false)));
        };
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(SmsTemplate::NAME, vec![template_id])
                    .read(environment, &["body"])
                    .await
            })
            .await;
        let template = rows?
            .first()
            .and_then(|row| row.get("body"))
            .and_then(Value::as_text)
            .unwrap_or_default()
            .to_owned();
        let Some((model, res_id)) = SmsRecipients::document(composer) else {
            return Ok(Json::String(template));
        };
        let rendered =
            QwebTemplateRenderer::render(environment, &template, &model, res_id, &json!({}), false)
                .await?;
        Ok(Json::String(rendered))
    }

    pub async fn send(environment: &mut Environment, ids: &[i64]) -> Result<Json, OrmError> {
        let composers = environment
            .browse(SmsComposer::NAME, ids.to_vec())
            .read(
                environment,
                &[
                    "composition_mode",
                    "res_model",
                    "res_id",
                    "number_field_name",
                    "recipient_single_number_itf",
                    "numbers",
                    "body",
                ],
            )
            .await?;
        for composer in composers {
            let composer = composer.to_json();
            let text = composer
                .get("body")
                .and_then(Json::as_str)
                .map(str::trim)
                .unwrap_or_default()
                .to_owned();
            if text.is_empty() {
                return Err(environment.user_error(Self::EMPTY_BODY));
            }
            let mode = composer.get("composition_mode").and_then(Json::as_str);
            match SmsRecipients::document(&composer) {
                Some((model, res_id)) if mode == Some(Self::COMMENT) => {
                    Self::send_on_record(environment, &composer, &model, res_id, &text).await?;
                }
                _ => Self::send_to_numbers(environment, &composer, &text).await?,
            }
        }
        Ok(ActionResponse::Notification(DisplayNotification::success(
            environment.translate(&Self::QUEUED),
        ))
        .into())
    }

    async fn send_on_record(
        environment: &mut Environment,
        composer: &Json,
        model: &str,
        res_id: i64,
        text: &str,
    ) -> Result<(), OrmError> {
        environment
            .ensure_operation(model, &Operation::Write, &[res_id])
            .await?;
        let number = composer
            .get("recipient_single_number_itf")
            .and_then(Json::as_str)
            .map(str::trim)
            .filter(|number| !number.is_empty())
            .map(str::to_owned);
        let field = SmsRecipients::number_field(composer);
        let current = SmsRecipients::number(environment, composer).await?;
        if let Some(number) = &number
            && current.as_str() != Some(number.as_str())
            && environment.registry().model(model)?.field(&field).is_ok()
        {
            environment
                .browse(model, vec![res_id])
                .write(
                    environment,
                    crisol_core::FieldValues::new().with(&field, number.as_str()),
                )
                .await?;
        }
        let recipient = SmsRecipient {
            partner_id: SmsRecipients::partner(environment, model, res_id).await?,
            number,
        };
        let country = SmsRecipients::country(environment, model, res_id).await?;
        SmsSendingLimit::ensure(environment, 1).await?;
        SmsPoster::post(environment, model, res_id, text, &[recipient], &country).await?;
        Ok(())
    }

    async fn send_to_numbers(
        environment: &mut Environment,
        composer: &Json,
        text: &str,
    ) -> Result<(), OrmError> {
        let numbers: Vec<String> = composer
            .get("numbers")
            .and_then(Json::as_str)
            .unwrap_or_default()
            .split([',', ';', '\n'])
            .map(str::trim)
            .filter(|number| !number.is_empty())
            .map(str::to_owned)
            .collect();
        if numbers.is_empty() {
            return Err(environment.user_error(Self::NO_RECIPIENT));
        }
        let country = PhoneCountries::of_company(environment)
            .await?
            .unwrap_or_default();
        SmsSendingLimit::ensure(environment, numbers.len()).await?;
        SmsPoster::send_to_numbers(environment, text, &numbers, &country).await?;
        Ok(())
    }
}
