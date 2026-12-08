use crisol_core::BoxFuture;
use crisol_module_base::models::User;
use crisol_orm::{
    Environment, ModuleRoute, OrmError, RouteAnswer, RouteContract, RouteMethod, RouteRequest,
    RouteResponse,
};
use serde_json::json;

/// `GET /auth/signup?token=` (Odoo's `/web/signup` page): the name and
/// login of a signup link, or 404 for a link that is not valid any more.
pub struct SignupInfoRoute;

impl SignupInfoRoute {
    pub const PATH: &'static str = "/auth/signup";
    pub const INVALID: &'static str = "The link is not valid or expired";
}

impl ModuleRoute for SignupInfoRoute {
    fn method(&self) -> RouteMethod {
        RouteMethod::Get
    }

    fn path(&self) -> &'static str {
        Self::PATH
    }

    fn summary(&self) -> &'static str {
        "The name and login of a signup or reset link"
    }

    fn contract(&self) -> RouteContract {
        RouteContract::new(
            Some(json!({
                "type": "object",
                "required": ["token"],
                "properties": { "token": { "type": "string", "description": "The token of the signup or reset link" } }
            })),
            RouteAnswer::Json(json!({
                "type": "object",
                "required": ["token", "name", "login"],
                "properties": {
                    "token": { "type": "string" },
                    "name": { "type": "string" },
                    "login": { "type": "string" }
                }
            })),
        )
        .refusing(&[404])
    }

    fn handle<'a>(
        &'a self,
        environment: &'a mut Environment,
        request: &'a RouteRequest,
    ) -> BoxFuture<'a, Result<RouteResponse, OrmError>> {
        Box::pin(async move {
            let token = request.query.get("token").cloned().unwrap_or_default();
            let info = environment
                .browse(User::NAME, Vec::new())
                .call(
                    environment,
                    "signup_retrieve_info",
                    json!({ "token": token }),
                )
                .await?;
            Ok(match info.is_object() {
                true => RouteResponse::Json(info),
                false => RouteResponse::NotFound(Self::INVALID.to_owned()),
            })
        })
    }
}
