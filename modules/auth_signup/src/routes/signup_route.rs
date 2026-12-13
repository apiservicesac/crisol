use crisol_core::BoxFuture;
use crisol_hooks::{
    ModuleRoute, RouteAnswer, RouteContract, RouteMethod, RouteRequest, RouteResponse,
};
use crisol_module_base::models::User;
use crisol_orm::{Environment, OrmError};
use crisol_security::Authenticator;
use serde_json::json;

// A signup link never skips the second factor.
pub struct SignupRoute;

impl ModuleRoute for SignupRoute {
    fn method(&self) -> RouteMethod {
        RouteMethod::Post
    }

    fn path(&self) -> &'static str {
        super::SignupInfoRoute::PATH
    }

    fn summary(&self) -> &'static str {
        "Set the password of a signup or reset link and sign in"
    }

    fn contract(&self) -> RouteContract {
        RouteContract::new(
            Some(json!({
                "type": "object",
                "required": ["token", "password"],
                "properties": {
                    "token": { "type": "string", "description": "The token of the signup or reset link" },
                    "password": { "type": "string", "format": "password" }
                }
            })),
            RouteAnswer::Session,
        )
        .refusing(&[422])
    }

    fn handle<'a>(
        &'a self,
        environment: &'a mut Environment,
        request: &'a RouteRequest,
    ) -> BoxFuture<'a, Result<RouteResponse, OrmError>> {
        Box::pin(async move {
            let password = request.body_text("password");
            let login = environment
                .browse(User::NAME, Vec::new())
                .call(
                    environment,
                    "signup",
                    json!({ "token": request.body_text("token"), "password": password }),
                )
                .await?;
            let login = login.as_str().map(str::to_owned).unwrap_or_default();
            let user_id = Authenticator::verify_credentials(environment, &login, password).await?;
            Ok(RouteResponse::SignIn { user_id })
        })
    }
}
