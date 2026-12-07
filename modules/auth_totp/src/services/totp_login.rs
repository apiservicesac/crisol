use chrono::Utc;
use crisol_core::{CodeTerm, FieldValues, Value};
use crisol_orm::{Environment, OrmError};
use serde_json::{Value as Json, json};

use super::{Base32, Totp, TotpRateLimit};

/// The second step of the login with an authenticator app (Odoo's
/// `_check_credentials` of type `totp`): five tries an hour, and a code
/// already used cannot be used again.
pub struct TotpLogin;

impl TotpLogin {
    pub const USER_MODEL: &'static str = "res.users";
    pub const KIND: &'static str = "totp";
    pub const WRONG_CODE: CodeTerm = CodeTerm::new(
        "auth_totp",
        "Verification failed, please double-check the 6-digit code",
        file!(),
    );
    pub const REUSED_CODE: CodeTerm = CodeTerm::new(
        "auth_totp",
        "Verification failed, please use the latest 6-digit code",
        file!(),
    );
    pub const INVALID_FORMAT: CodeTerm =
        CodeTerm::new("auth_totp", "Invalid authentication code format.", file!());
    pub const MESSAGES: [CodeTerm; 3] = [Self::WRONG_CODE, Self::REUSED_CODE, Self::INVALID_FORMAT];

    /// The user's secret and last used counter.
    pub async fn secret(
        environment: &mut Environment,
        user_id: i64,
    ) -> Result<(Option<String>, Option<i64>), OrmError> {
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Self::USER_MODEL, vec![user_id])
                    .read(environment, &["totp_secret", "totp_last_counter"])
                    .await
            })
            .await;
        let row = rows?.into_iter().next().unwrap_or_default();
        Ok((
            row.get("totp_secret")
                .and_then(Value::as_text)
                .filter(|secret| !secret.trim().is_empty())
                .map(str::to_owned),
            row.get("totp_last_counter").and_then(Value::as_integer),
        ))
    }

    /// A code typed by the user as a number, `None` when it is not one.
    pub fn parse_code(code: &str) -> Option<u32> {
        let digits: String = code
            .chars()
            .filter(|character| !character.is_whitespace())
            .collect();
        if digits.is_empty() || !digits.chars().all(|character| character.is_ascii_digit()) {
            return None;
        }
        digits.parse().ok()
    }

    /// `{"ok": true}` or `{"error": "<message>"}`; attempts are counted
    /// whatever the outcome, so the caller commits.
    pub async fn check(
        environment: &mut Environment,
        user_id: i64,
        code: &str,
        ip: Option<&str>,
    ) -> Result<Json, OrmError> {
        let Some(code) = Self::parse_code(code) else {
            return Ok(Self::error(environment, Self::INVALID_FORMAT));
        };
        if let Some(reached) =
            TotpRateLimit::attempt(environment, user_id, TotpRateLimit::CODE_CHECK, ip).await?
        {
            return Ok(json!({ "error": reached }));
        }
        let (Some(secret), last_counter) = Self::secret(environment, user_id).await? else {
            return Ok(Self::error(environment, Self::WRONG_CODE));
        };
        let Some(key) = Base32::decode(&secret) else {
            return Ok(Self::error(environment, Self::WRONG_CODE));
        };
        let Some(counter) =
            Totp::new(key).matches(code, Utc::now().timestamp(), Totp::WINDOW, Totp::TIMESTEP)
        else {
            return Ok(Self::error(environment, Self::WRONG_CODE));
        };
        let counter = i64::try_from(counter).unwrap_or(i64::MAX);
        if last_counter.is_some_and(|last| counter <= last) {
            return Ok(Self::error(environment, Self::REUSED_CODE));
        }
        let written = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Self::USER_MODEL, vec![user_id])
                    .write(
                        environment,
                        FieldValues::new().with("totp_last_counter", counter),
                    )
                    .await
            })
            .await;
        written?;
        TotpRateLimit::purge(environment, user_id, TotpRateLimit::CODE_CHECK).await?;
        Ok(json!({ "ok": true }))
    }

    fn error(environment: &Environment, term: CodeTerm) -> Json {
        json!({ "error": environment.translate(&term) })
    }
}
