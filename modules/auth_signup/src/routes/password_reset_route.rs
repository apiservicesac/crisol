use std::time::Duration;

use crisol_core::BoxFuture;
use crisol_module_base::models::User;
use crisol_orm::{
    Environment, ModuleRoute, OrmError, RouteAnswer, RouteAttemptKey, RouteAttemptLimit,
    RouteContract, RouteMethod, RouteRequest, RouteResponse,
};
use serde_json::json;

/// `POST /auth/reset_password` `{ "login" }` (Odoo's
/// `/web/reset_password`): emails a reset link to the user of that login or
/// email. A login and an address only ask for a few links an hour; the
/// server answers 204 before the link is sent, whether the account exists
/// or not, so neither the answer nor its time tells.
pub struct PasswordResetRoute;

impl PasswordResetRoute {
    pub const PATH: &'static str = "/auth/reset_password";
    pub const ONE_HOUR: Duration = Duration::from_secs(3600);
    pub const BY_LOGIN: RouteAttemptLimit = RouteAttemptLimit {
        name: "auth_signup.reset_by_login",
        key: RouteAttemptKey::BodyText("login"),
        attempts: 3,
        window: Self::ONE_HOUR,
    };
    pub const BY_ADDRESS: RouteAttemptLimit = RouteAttemptLimit {
        name: "auth_signup.reset_by_address",
        key: RouteAttemptKey::ClientAddress,
        attempts: 10,
        window: Self::ONE_HOUR,
    };
}

impl ModuleRoute for PasswordResetRoute {
    fn method(&self) -> RouteMethod {
        RouteMethod::Post
    }

    fn path(&self) -> &'static str {
        Self::PATH
    }

    fn summary(&self) -> &'static str {
        "Email a password reset link"
    }

    fn contract(&self) -> RouteContract {
        RouteContract::new(
            Some(json!({
                "type": "object",
                "required": ["login"],
                "properties": { "login": { "type": "string", "description": "The login or email of the account" } }
            })),
            RouteAnswer::NoContent,
        )
    }

    fn attempt_limits(&self) -> Vec<RouteAttemptLimit> {
        vec![Self::BY_ADDRESS, Self::BY_LOGIN]
    }

    fn runs_after_answer(&self) -> bool {
        true
    }

    fn handle<'a>(
        &'a self,
        environment: &'a mut Environment,
        request: &'a RouteRequest,
    ) -> BoxFuture<'a, Result<RouteResponse, OrmError>> {
        Box::pin(async move {
            environment
                .browse(User::NAME, Vec::new())
                .call(
                    environment,
                    "reset_password",
                    json!({ "login": request.body_text("login") }),
                )
                .await?;
            Ok(RouteResponse::NoContent)
        })
    }
}
