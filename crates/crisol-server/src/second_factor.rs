use axum::http::HeaderMap;
use crisol_orm::{Environment, MethodExposure};
use crisol_security::UserContextLoader;
use serde_json::{Value as Json, json};

use crate::ApiError;
use crate::http::{RequestClient, RequestCookies};

/// Whether a login needs a second step (Odoo's `_mfa_type`): the server
/// only calls the private methods modules declare on `res.users`, so it
/// works without them. The second step itself is a route of the module
/// (`auth_totp`'s `POST /session/mfa`).
///
/// | Method | Arguments | Answer |
/// |---|---|---|
/// | `mfa_type` | `{}` | the kind of second factor (`totp`, `totp_mail`) or `false` |
/// | `mfa_trusted_device` | `{"cookies"}` | whether the browser's cookies hold a trusted device |
/// | `mfa_prepare` | `{"ip", "device", "browser"}` | sends what the user needs (the code by email), `{"error"}` when it cannot |
pub(crate) struct SecondFactor;

impl SecondFactor {
    pub(crate) const USER_MODEL: &'static str = "res.users";
    pub(crate) const TYPE_METHOD: &'static str = "mfa_type";
    pub(crate) const TRUSTED_DEVICE_METHOD: &'static str = "mfa_trusted_device";
    pub(crate) const PREPARE_METHOD: &'static str = "mfa_prepare";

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
        let trusted = Self::call(
            environment,
            user_id,
            Self::TRUSTED_DEVICE_METHOD,
            json!({ "cookies": RequestCookies::of(headers) }),
        )
        .await?;
        if trusted == Some(Json::Bool(true)) {
            return Ok(None);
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
