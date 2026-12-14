use chrono::Utc;
use crisol_core::{CodeTerm, ExternalIdentifier, FieldValues, UserMessage, Value};
use crisol_module_base::models::User;
use crisol_module_mail::models::Mail;
use crisol_module_mail::services::{MailQueue, TemplateMailer};
use crisol_orm::{Environment, OrmError};
use serde_json::json;

use super::{DigestKpis, DigestPeriod, DigestTips, DigestUnsubscribeToken};
use crate::DigestModule;
use crate::models::Digest;

pub struct DigestSender;

impl DigestSender {
    pub const TEMPLATE: ExternalIdentifier =
        ExternalIdentifier::from_static("digest.digest_mail_main");
    pub const DELIVERY_FAILED: CodeTerm = CodeTerm::new(
        DigestModule::NAME,
        "The digest could not be delivered: %s",
        file!(),
    );

    pub async fn send(environment: &mut Environment, digest: i64) -> Result<usize, OrmError> {
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Digest::NAME, vec![digest])
                    .read(environment, &["user_ids", "company_id", "periodicity"])
                    .await
            })
            .await?;
        let Some(row) = rows.first() else {
            return Ok(0);
        };
        let users = match row.get("user_ids") {
            Some(Value::Ids(ids)) => ids.clone(),
            _ => Vec::new(),
        };
        let company = row
            .get("company_id")
            .and_then(Value::as_integer)
            .unwrap_or(1);
        let periodicity = row
            .get("periodicity")
            .and_then(Value::as_text)
            .unwrap_or(DigestPeriod::DAILY)
            .to_owned();
        let figures = DigestKpis::figures(environment, digest, company, Utc::now()).await?;
        let kpis: Vec<serde_json::Value> = figures.iter().map(|figure| figure.to_json()).collect();
        let template = environment.reference(&Self::TEMPLATE).await?;
        let mut sent = 0;
        for user in &users {
            let tip = DigestTips::next_for(environment, *user).await?;
            let unsubscribe_url = DigestUnsubscribeToken::url(environment, digest, *user).await?;
            let context = json!({"kpis": kpis, "tip": tip, "unsubscribe_url": unsubscribe_url, "user_id": user});
            let mail = environment
                .as_superuser(async |environment| {
                    TemplateMailer::send_mail(environment, template, digest, &context).await
                })
                .await?;
            Self::address(environment, mail, *user).await?;
            MailQueue::send(environment, &[mail]).await?;
            if let Some(reason) = MailQueue::failure(environment, mail).await? {
                return Err(environment
                    .user_error(UserMessage::new(Self::DELIVERY_FAILED).argument(reason)));
            }
            sent += 1;
        }
        let next = DigestPeriod::next_run(&periodicity, Utc::now().date_naive());
        environment
            .as_superuser(async |environment| {
                environment
                    .browse(Digest::NAME, vec![digest])
                    .write(
                        environment,
                        FieldValues::new().with("next_run_date", Value::from(next.to_string())),
                    )
                    .await
            })
            .await?;
        Ok(sent)
    }

    async fn address(environment: &mut Environment, mail: i64, user: i64) -> Result<(), OrmError> {
        environment
            .as_superuser(async |environment| {
                let users = environment
                    .browse(User::NAME, vec![user])
                    .read(environment, &["partner_id"])
                    .await?;
                let partner = users
                    .first()
                    .and_then(|row| row.get("partner_id"))
                    .and_then(Value::as_integer);
                let Some(partner) = partner else {
                    return Ok(());
                };
                environment
                    .browse(Mail::NAME, vec![mail])
                    .write(
                        environment,
                        FieldValues::new().with("recipient_ids", Value::Ids(vec![partner])),
                    )
                    .await
            })
            .await
    }
}
