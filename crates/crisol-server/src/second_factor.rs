use axum::http::{HeaderMap, HeaderValue, header};
use crisol_orm::{Environment, MethodExposure};
use crisol_security::UserContextLoader;
use serde_json::{Value as Json, json};

use crate::ApiError;
use crate::http::RequestClient;

/// The second step of the login, when a module asks for one (Odoo's
/// `_mfa_type` and `/web/login/totp`): the server only calls the private
/// methods those modules declare on `res.users`, so it works without them.
///
/// | Method | Arguments | Answer |
/// |---|---|---|
/// | `mfa_type` | `{}` | the kind of second factor (`totp`, `totp_mail`) or `false` |
/// | `mfa_trusted_device` | `{"key"}` | whether the browser's trusted device key is valid |
/// | `mfa_prepare` | `{"ip", "device", "browser"}` | sends what the user needs (the code by email), `{"error"}` when it cannot |
/// | `mfa_check` | `{"code", "ip"}` | `{"ok": true}` or `{"error": "<message>"}` |
/// | `mfa_trust_device` | `{"name"}` | `{"key", "max_age"}` of a new trusted device |
pub(crate) struct SecondFactor;

impl SecondFactor {
    pub(crate) const USER_MODEL: &'static str = "res.users";
    pub(crate) const TYPE_METHOD: &'static str = "mfa_type";
    pub(crate) const TRUSTED_DEVICE_METHOD: &'static str = "mfa_trusted_device";
    pub(crate) const PREPARE_METHOD: &'static str = "mfa_prepare";
    pub(crate) const CHECK_METHOD: &'static str = "mfa_check";
    pub(crate) const TRUST_DEVICE_METHOD: &'static str = "mfa_trust_device";
    /// Odoo's cookie of a trusted browser.
    pub(crate) const TRUSTED_DEVICE_COOKIE: &'static str = "td_id";

    /// Speaks the user's language from now on: the messages of the second
    /// step (a wrong code, an email that could not be sent) are theirs.
    pub(crate) async fn speak_language_of(
        environment: &mut Environment,
        user_id: i64,
    ) -> Result<(), ApiError> {
        let user = UserContextLoader::load(environment, user_id).await?;
        environment.context_mut().set_language(&user.language);
        Ok(())
    }

    /// The second factor the user still has to give, `None` when there is
    /// none or this browser is trusted.
    pub(crate) async fn required(
        environment: &mut Environment,
        user_id: i64,
        headers: &HeaderMap,
    ) -> Result<Option<String>, ApiError> {
        let kind = Self::call(environment, user_id, Self::TYPE_METHOD, json!({})).await?;
        let Some(kind) = kind.as_ref().and_then(Json::as_str).map(str::to_owned) else {
            return Ok(None);
        };
        if let Some(key) = Self::trusted_device_key(headers) {
            let trusted = Self::call(
                environment,
                user_id,
                Self::TRUSTED_DEVICE_METHOD,
                json!({ "key": key }),
            )
            .await?;
            if trusted == Some(Json::Bool(true)) {
                return Ok(None);
            }
        }
        Ok(Some(kind))
    }

    /// Lets the module send what the user needs to answer (an email code);
    /// answers why it could not, if it could not.
    pub(crate) async fn prepare(
        environment: &mut Environment,
        user_id: i64,
        headers: &HeaderMap,
    ) -> Result<Option<String>, ApiError> {
        let client = RequestClient::describe(headers);
        let answer = Self::call(
            environment,
            user_id,
            Self::PREPARE_METHOD,
            json!({
                "ip": client.ip_address,
                "device": client.platform(),
                "browser": client.browser(),
            }),
        )
        .await?;
        Ok(answer
            .as_ref()
            .and_then(|answer| answer.get("error"))
            .and_then(Json::as_str)
            .map(str::to_owned))
    }

    /// `Ok(None)` when the code is right, else the reason to show.
    pub(crate) async fn check(
        environment: &mut Environment,
        user_id: i64,
        code: &str,
        headers: &HeaderMap,
    ) -> Result<Option<String>, ApiError> {
        let client = RequestClient::describe(headers);
        let answer = Self::call(
            environment,
            user_id,
            Self::CHECK_METHOD,
            json!({ "code": code, "ip": client.ip_address }),
        )
        .await?
        .unwrap_or_default();
        if answer.get("ok") == Some(&Json::Bool(true)) {
            return Ok(None);
        }
        Ok(Some(
            answer
                .get("error")
                .and_then(Json::as_str)
                .unwrap_or("Verification failed, please double-check the 6-digit code")
                .to_owned(),
        ))
    }

    /// The cookie trusting this browser, when the module gives a key.
    pub(crate) async fn trust_device(
        environment: &mut Environment,
        user_id: i64,
        headers: &HeaderMap,
        secure: bool,
    ) -> Result<Option<HeaderValue>, ApiError> {
        let client = RequestClient::describe(headers);
        let name = format!(
            "{} on {}",
            Self::capitalized(client.browser().unwrap_or("Browser")),
            Self::capitalized(client.platform().unwrap_or("unknown platform"))
        );
        let answer = Self::call(
            environment,
            user_id,
            Self::TRUST_DEVICE_METHOD,
            json!({ "name": name }),
        )
        .await?
        .unwrap_or_default();
        let (Some(key), Some(max_age)) = (
            answer.get("key").and_then(Json::as_str),
            answer.get("max_age").and_then(Json::as_i64),
        ) else {
            return Ok(None);
        };
        let secure = if secure { "; Secure" } else { "" };
        let cookie = format!(
            "{}={key}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}{secure}",
            Self::TRUSTED_DEVICE_COOKIE
        );
        Ok(HeaderValue::from_str(&cookie).ok())
    }

    fn trusted_device_key(headers: &HeaderMap) -> Option<String> {
        headers
            .get_all(header::COOKIE)
            .iter()
            .filter_map(|value| value.to_str().ok())
            .flat_map(|value| value.split(';'))
            .filter_map(|pair| pair.trim().split_once('='))
            .find(|(name, _)| *name == Self::TRUSTED_DEVICE_COOKIE)
            .map(|(_, value)| value.to_owned())
    }

    fn capitalized(text: &str) -> String {
        let mut characters = text.chars();
        match characters.next() {
            Some(first) => first.to_uppercase().chain(characters).collect(),
            None => String::new(),
        }
    }

    /// A private method of `res.users` on the user, as the superuser;
    /// `None` when no installed module declares it.
    async fn call(
        environment: &mut Environment,
        user_id: i64,
        method: &str,
        arguments: Json,
    ) -> Result<Option<Json>, ApiError> {
        let registry = environment.registry().clone();
        let Ok(chain) = registry.method(Self::USER_MODEL, method) else {
            return Ok(None);
        };
        if chain.exposure != MethodExposure::Private {
            return Ok(None);
        }
        Ok(Some(
            environment
                .browse(Self::USER_MODEL, vec![user_id])
                .call(environment, method, arguments)
                .await?,
        ))
    }
}
