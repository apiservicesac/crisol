use crisol_core::BoxFuture;
use crisol_hooks::{
    ModuleRoute, RouteAnswer, RouteContract, RouteMethod, RouteRequest, RouteResponse,
};
use crisol_orm::{Environment, OrmError};
use serde_json::json;

use crate::services::SignupPolicy;

pub struct SignupOptionsRoute;

impl SignupOptionsRoute {
    pub const PATH: &'static str = "/auth/signup_options";
}

impl ModuleRoute for SignupOptionsRoute {
    fn method(&self) -> RouteMethod {
        RouteMethod::Get
    }

    fn path(&self) -> &'static str {
        Self::PATH
    }

    fn summary(&self) -> &'static str {
        "Whether the sign-in page offers password reset and free sign up"
    }

    fn contract(&self) -> RouteContract {
        RouteContract::new(
            None,
            RouteAnswer::Json(json!({
                "type": "object",
                "required": ["reset_password", "uninvited_signup"],
                "properties": {
                    "reset_password": { "type": "boolean" },
                    "uninvited_signup": { "type": "boolean" }
                }
            })),
        )
    }

    fn handle<'a>(
        &'a self,
        environment: &'a mut Environment,
        request: &'a RouteRequest,
    ) -> BoxFuture<'a, Result<RouteResponse, OrmError>> {
        let _ = request;
        Box::pin(async move {
            environment
                .as_superuser(async |environment| {
                    Ok(RouteResponse::Json(json!({
                        "reset_password": SignupPolicy::reset_allowed(environment).await?,
                        "uninvited_signup": SignupPolicy::free_signup(environment).await?,
                    })))
                })
                .await
        })
    }
}
