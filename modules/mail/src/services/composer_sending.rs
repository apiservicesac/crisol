use crisol_core::{CodeTerm, Value};
use crisol_orm::{Environment, OrmError};

use chrono::Utc;

use super::{CurrentPartner, MessagePoster, PostedMessage, ScheduledMessages};
use crate::MailModule;
use crate::models::ComposeMessage;

pub struct ComposerSending;

impl ComposerSending {
    pub const EMPTY: CodeTerm = CodeTerm::new(
        MailModule::NAME,
        "Write a message or attach a file before sending.",
        file!(),
    );
    pub const NO_RECORDS: CodeTerm = CodeTerm::new(
        MailModule::NAME,
        "The message has no record to be posted on.",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 2] = [Self::EMPTY, Self::NO_RECORDS];

    pub async fn send(environment: &mut Environment, wizard_id: i64) -> Result<(), OrmError> {
        let rows = environment
            .browse(ComposeMessage::NAME, vec![wizard_id])
            .read(
                environment,
                &[
                    "model",
                    "res_ids",
                    "subject",
                    "body",
                    "partner_ids",
                    "attachment_ids",
                    "subtype_is_log",
                    "email_cc",
                    "scheduled_date",
                ],
            )
            .await?;
        let Some(wizard) = rows.first() else {
            return Ok(());
        };
        let model = wizard
            .get("model")
            .and_then(Value::as_text)
            .unwrap_or_default()
            .to_owned();
        let res_ids: Vec<i64> = wizard
            .get("res_ids")
            .and_then(Value::as_text)
            .and_then(|text| serde_json::from_str(text).ok())
            .unwrap_or_default();
        if res_ids.is_empty() {
            return Err(environment.user_error(Self::NO_RECORDS));
        }
        let ids = |name: &str| match wizard.get(name) {
            Some(Value::Ids(ids)) => ids.clone(),
            _ => Vec::new(),
        };
        let body = wizard
            .get("body")
            .and_then(Value::as_text)
            .unwrap_or_default()
            .to_owned();
        let attachment_ids = ids("attachment_ids");
        if body.trim().is_empty() && attachment_ids.is_empty() {
            return Err(environment.user_error(Self::EMPTY));
        }
        let note = wizard.get("subtype_is_log") == Some(&Value::Boolean(true));
        let mut posted = if note {
            PostedMessage::note(&body)
        } else {
            PostedMessage::new(&body, PostedMessage::DISCUSSION_SUBTYPE)
                .partners(ids("partner_ids"))
        };
        posted.subject = wizard
            .get("subject")
            .and_then(Value::as_text)
            .filter(|subject| !subject.trim().is_empty())
            .map(str::to_owned);
        posted.attachment_ids = attachment_ids;
        let posted = posted.email_cc(
            wizard
                .get("email_cc")
                .and_then(Value::as_text)
                .map(str::to_owned),
        );
        if let Some(Value::DateTime(scheduled_date)) = wizard.get("scheduled_date")
            && *scheduled_date > Utc::now()
        {
            let author = CurrentPartner::of(environment).await?;
            ScheduledMessages::schedule(
                environment,
                &model,
                &res_ids,
                &posted.author(author),
                *scheduled_date,
            )
            .await?;
            return Ok(());
        }
        let messages: Vec<(i64, PostedMessage)> =
            res_ids.iter().map(|id| (*id, posted.clone())).collect();
        MessagePoster::post_many(environment, &model, &messages).await?;
        Ok(())
    }
}
