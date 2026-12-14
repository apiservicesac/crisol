use std::time::Duration;

use crisol_core::BoxFuture;
use crisol_hooks::{
    ModuleRoute, RouteAnswer, RouteAttemptKey, RouteAttemptLimit, RouteContract, RouteMethod,
    RouteRequest, RouteResponse,
};
use crisol_orm::{Environment, OrmError};
use serde_json::json;

use crate::services::{DigestSubscriptions, DigestUnsubscribeToken};

pub struct DigestUnsubscribeRoute;

impl DigestUnsubscribeRoute {
    pub const PATH: &'static str = "/digest/{id}/unsubscribe";
    pub const BY_ADDRESS: RouteAttemptLimit = RouteAttemptLimit {
        name: "digest.unsubscribe_by_address",
        key: RouteAttemptKey::ClientAddress,
        attempts: 60,
        window: Duration::from_secs(60),
    };
}

impl ModuleRoute for DigestUnsubscribeRoute {
    fn method(&self) -> RouteMethod {
        RouteMethod::Get
    }

    fn path(&self) -> &'static str {
        Self::PATH
    }

    fn summary(&self) -> &'static str {
        "Stops a digest for the user of the link"
    }

    fn contract(&self) -> RouteContract {
        RouteContract::new(
            None,
            RouteAnswer::Json(json!({
                "type": "object",
                "required": ["unsubscribed"],
                "properties": { "unsubscribed": { "type": "boolean" } }
            })),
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
            let number = |value: Option<&String>| value.and_then(|text| text.parse::<i64>().ok());
            let (Some(digest), Some(user)) = (
                number(request.path_parameters.get("id")),
                number(request.query.get("user_id")),
            ) else {
                return Ok(RouteResponse::BadRequest(
                    "The link is incomplete.".to_owned(),
                ));
            };
            let token = request.query.get("token").cloned().unwrap_or_default();
            if !DigestUnsubscribeToken::matches(environment, digest, user, &token).await? {
                return Ok(RouteResponse::Refused("The link is not valid.".to_owned()));
            }
            DigestSubscriptions::remove_user(environment, digest, user).await?;
            Ok(RouteResponse::Json(json!({ "unsubscribed": true })))
        })
    }
}
