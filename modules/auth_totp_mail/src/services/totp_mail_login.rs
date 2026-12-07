use chrono::Utc;
use crisol_core::CodeTerm;
use crisol_module_auth_totp::services::{Totp, TotpLogin, TotpRateLimit};
use crisol_module_base::services::XmlReferences;
use crisol_module_mail::services::{MailQueue, TemplateMailer};
use crisol_orm::{Environment, OrmError};
use serde_json::{Value as Json, json};

use super::MailCodeKey;

/// The second factor by email (Odoo's `totp_mail`): a six-digit code valid
/// for the hour, sent at login (five emails an hour at most) and checked
/// like the app's (five tries an hour).
pub struct TotpMailLogin;

impl TotpMailLogin {
    pub const TEMPLATE: &'static str = "auth_totp_mail.mail_template_totp_mail_code";
    pub const TIMESTEP: i64 = 3600;
    pub const NOT_AVAILABLE: &'static str = "N/A";
    pub const EXPIRATION: CodeTerm = CodeTerm::new("auth_totp_mail", "1 hour", file!());
    pub const DELIVERY_FAILED: CodeTerm = CodeTerm::new(
        "auth_totp_mail",
        "The code could not be sent by email: %s",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 2] = [Self::EXPIRATION, Self::DELIVERY_FAILED];

    /// The code of this hour.
    pub async fn code(environment: &mut Environment, user_id: i64) -> Result<String, OrmError> {
        let key = MailCodeKey::of(environment, user_id).await?;
        let counter = u64::try_from(Utc::now().timestamp() / Self::TIMESTEP).unwrap_or_default();
        Ok(Totp::new(key).code(counter))
    }

    /// Emails the code at once; answers `{"error"}` when the limit is
    /// reached or the email fails, so the login page can say it.
    pub async fn send(
        environment: &mut Environment,
        user_id: i64,
        client: &Json,
    ) -> Result<Json, OrmError> {
        let ip = client.get("ip").and_then(Json::as_str);
        if let Some(reached) =
            TotpRateLimit::attempt(environment, user_id, TotpRateLimit::SEND_EMAIL, ip).await?
        {
            return Ok(json!({ "error": reached }));
        }
        let code = Self::code(environment, user_id).await?;
        let detail = |key: &str| {
            client
                .get(key)
                .and_then(Json::as_str)
                .filter(|value| !value.is_empty())
                .unwrap_or(Self::NOT_AVAILABLE)
                .to_owned()
        };
        let context = json!({
            "code": code,
            "expiration": environment.translate(&Self::EXPIRATION),
            "location": Self::NOT_AVAILABLE,
            "device": detail("device"),
            "browser": detail("browser"),
            "ip": detail("ip"),
        });
        let template_id = XmlReferences::record_id(environment, Self::TEMPLATE).await?;
        let sent = environment
            .as_superuser(async |environment| {
                let mail_id =
                    TemplateMailer::send_mail(environment, template_id, user_id, &context).await?;
                MailQueue::send(environment, &[mail_id]).await?;
                MailQueue::failure(environment, mail_id).await
            })
            .await;
        Ok(match sent? {
            Some(reason) => json!({
                "error": environment.translate(&Self::DELIVERY_FAILED).replace("%s", &reason)
            }),
            None => json!({ "ok": true }),
        })
    }

    /// `{"ok": true}` or `{"error"}`, as `TotpLogin::check`.
    pub async fn check(
        environment: &mut Environment,
        user_id: i64,
        code: &str,
        ip: Option<&str>,
    ) -> Result<Json, OrmError> {
        let Some(code) = TotpLogin::parse_code(code) else {
            return Ok(json!({ "error": environment.translate(&TotpLogin::INVALID_FORMAT) }));
        };
        if let Some(reached) =
            TotpRateLimit::attempt(environment, user_id, TotpRateLimit::CODE_CHECK, ip).await?
        {
            return Ok(json!({ "error": reached }));
        }
        let key = MailCodeKey::of(environment, user_id).await?;
        let matched =
            Totp::new(key).matches(code, Utc::now().timestamp(), Self::TIMESTEP, Self::TIMESTEP);
        if matched.is_none() {
            return Ok(json!({ "error": environment.translate(&TotpLogin::WRONG_CODE) }));
        }
        TotpRateLimit::purge(environment, user_id, TotpRateLimit::CODE_CHECK).await?;
        TotpRateLimit::purge(environment, user_id, TotpRateLimit::SEND_EMAIL).await?;
        Ok(json!({ "ok": true }))
    }
}
