use std::time::Duration;

use crisol_core::BoxFuture;
use crisol_hooks::{
    ModuleRoute, RouteAnswer, RouteAttemptKey, RouteAttemptLimit, RouteContract, RouteMethod,
    RouteRequest, RouteResponse,
};
use crisol_module_base::models::User;
use crisol_orm::{Environment, OrmError};
use serde_json::json;

use crate::services::SignupPolicy;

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
            let allowed = environment
                .as_superuser(async |environment| SignupPolicy::reset_allowed(environment).await)
                .await?;
            if !allowed {
                return Ok(RouteResponse::Refused(
                    "Password reset is disabled.".to_owned(),
                ));
            }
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
