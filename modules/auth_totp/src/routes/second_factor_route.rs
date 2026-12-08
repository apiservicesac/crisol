use crisol_core::BoxFuture;
use crisol_module_base::models::User;
use crisol_orm::{
    Environment, ModuleRoute, OrmError, RouteAccess, RouteAnswer, RouteContract, RouteCookie,
    RouteMethod, RouteRequest, RouteResponse,
};
use serde_json::{Value as Json, json};

use crate::services::{TotpLogin, TrustedDevices};

/// `POST /session/mfa` `{ "code", "remember" }` (Odoo's `/web/login/totp`):
/// the second factor of a pending session. A wrong code is refused (and
/// counted by `mfa_check`) without ending the session; the right one
/// completes it, and `remember` trusts the browser with the `td_id` cookie.
pub struct SecondFactorRoute;

impl SecondFactorRoute {
    pub const PATH: &'static str = "/session/mfa";

    /// The trusted device's name: `Chrome on Linux`.
    fn device_name(request: &RouteRequest) -> String {
        format!(
            "{} on {}",
            Self::capitalized(request.client_browser.as_deref().unwrap_or("Browser")),
            Self::capitalized(
                request
                    .client_platform
                    .as_deref()
                    .unwrap_or("unknown platform")
            )
        )
    }

    fn capitalized(text: &str) -> String {
        let mut characters = text.chars();
        match characters.next() {
            Some(first) => first.to_uppercase().chain(characters).collect(),
            None => String::new(),
        }
    }
}

impl ModuleRoute for SecondFactorRoute {
    fn method(&self) -> RouteMethod {
        RouteMethod::Post
    }

    fn path(&self) -> &'static str {
        Self::PATH
    }

    fn summary(&self) -> &'static str {
        "Give the second factor of a pending login (code, remember this browser)"
    }

    fn contract(&self) -> RouteContract {
        RouteContract::new(
            Some(json!({
                "type": "object",
                "required": ["code"],
                "properties": {
                    "code": { "type": "string", "description": "The six digits of the authenticator app or the email" },
                    "remember": { "type": "boolean", "description": "Trust this browser (the td_id cookie)" }
                }
            })),
            RouteAnswer::Session,
        )
        .refusing(&[422])
    }

    fn access(&self) -> RouteAccess {
        RouteAccess::PendingSession
    }

    fn handle<'a>(
        &'a self,
        environment: &'a mut Environment,
        request: &'a RouteRequest,
    ) -> BoxFuture<'a, Result<RouteResponse, OrmError>> {
        Box::pin(async move {
            let user_id = request.user_id.unwrap_or_default();
            let answer = environment
                .browse(User::NAME, vec![user_id])
                .call(
                    environment,
                    "mfa_check",
                    json!({ "code": request.body_text("code").trim(), "ip": request.client_address }),
                )
                .await?;
            if answer.get("ok") != Some(&Json::Bool(true)) {
                let reason = match answer.get("error").and_then(Json::as_str) {
                    Some(reason) => reason.to_owned(),
                    None => environment.translate(&TotpLogin::WRONG_CODE),
                };
                return Ok(RouteResponse::Refused(reason));
            }
            let mut cookies = Vec::new();
            if request.body.get("remember") == Some(&Json::Bool(true)) {
                let device =
                    TrustedDevices::trust(environment, user_id, &Self::device_name(request))
                        .await?;
                if let (Some(key), Some(max_age)) = (
                    device.get("key").and_then(Json::as_str),
                    device.get("max_age").and_then(Json::as_i64),
                ) {
                    cookies.push(RouteCookie {
                        name: TrustedDevices::COOKIE.to_owned(),
                        value: key.to_owned(),
                        max_age_seconds: max_age,
                    });
                }
            }
            Ok(RouteResponse::SessionCompleted { cookies })
        })
    }
}
