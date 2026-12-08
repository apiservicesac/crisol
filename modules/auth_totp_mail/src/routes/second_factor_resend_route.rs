use crisol_core::BoxFuture;
use crisol_module_base::models::User;
use crisol_orm::{
    Environment, ModuleRoute, OrmError, RouteAccess, RouteAnswer, RouteContract, RouteMethod,
    RouteRequest, RouteResponse,
};
use serde_json::{Value as Json, json};

/// `POST /session/mfa/resend` (Odoo's `/web/login/totp/resend_email`): sends
/// the code of a pending session by email again.
pub struct SecondFactorResendRoute;

impl SecondFactorResendRoute {
    pub const PATH: &'static str = "/session/mfa/resend";
}

impl ModuleRoute for SecondFactorResendRoute {
    fn method(&self) -> RouteMethod {
        RouteMethod::Post
    }

    fn path(&self) -> &'static str {
        Self::PATH
    }

    fn summary(&self) -> &'static str {
        "Send the second factor's email again"
    }

    fn contract(&self) -> RouteContract {
        RouteContract::new(None, RouteAnswer::NoContent).refusing(&[422])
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
            let answer = environment
                .browse(User::NAME, vec![request.user_id.unwrap_or_default()])
                .call(
                    environment,
                    "mfa_prepare",
                    json!({
                        "ip": request.client_address,
                        "device": request.client_platform,
                        "browser": request.client_browser,
                    }),
                )
                .await?;
            Ok(match answer.get("error").and_then(Json::as_str) {
                Some(problem) => RouteResponse::Refused(problem.to_owned()),
                None => RouteResponse::NoContent,
            })
        })
    }
}
