use std::time::Duration;

use crisol_core::BoxFuture;
use crisol_hooks::{
    ModuleRoute, RouteAnswer, RouteAttemptKey, RouteAttemptLimit, RouteContract, RouteMethod,
    RouteRequest, RouteResponse,
};
use crisol_orm::{Environment, OrmError};
use serde_json::json;

use crate::services::{FreeSignups, SignupPolicy};

pub struct FreeSignupRoute;

impl FreeSignupRoute {
    pub const PATH: &'static str = "/auth/signup_free";
    pub const BY_ADDRESS: RouteAttemptLimit = RouteAttemptLimit {
        name: "auth_signup.free_signup_by_address",
        key: RouteAttemptKey::ClientAddress,
        attempts: 5,
        window: Duration::from_secs(3600),
    };
}

impl ModuleRoute for FreeSignupRoute {
    fn method(&self) -> RouteMethod {
        RouteMethod::Post
    }

    fn path(&self) -> &'static str {
        Self::PATH
    }

    fn summary(&self) -> &'static str {
        "Create a portal account when free sign up is enabled"
    }

    fn contract(&self) -> RouteContract {
        RouteContract::new(
            Some(json!({
                "type": "object",
                "required": ["name", "login", "password"],
                "properties": {
                    "name": { "type": "string" },
                    "login": { "type": "string", "description": "The email address, used to sign in" },
                    "password": { "type": "string", "format": "password" }
                }
            })),
            RouteAnswer::Session,
        )
    }

    fn attempt_limits(&self) -> Vec<RouteAttemptLimit> {
        vec![Self::BY_ADDRESS]
    }

    fn handle<'a>(
        &'a self,
        environment: &'a mut Environment,
        request: &'a RouteRequest,
    ) -> BoxFuture<'a, Result<RouteResponse, OrmError>> {
        Box::pin(async move {
            let allowed = environment
                .as_superuser(async |environment| SignupPolicy::free_signup(environment).await)
                .await?;
            if !allowed {
                return Ok(RouteResponse::Refused(
                    "Free sign up is disabled.".to_owned(),
                ));
            }
            let user_id = FreeSignups::create(
                environment,
                request.body_text("name"),
                request.body_text("login"),
                request.body_text("password"),
            )
            .await?;
            Ok(RouteResponse::SignIn { user_id })
        })
    }
}
