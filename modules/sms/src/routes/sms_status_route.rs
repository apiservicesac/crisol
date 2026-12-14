use std::time::Duration;

use crisol_core::BoxFuture;
use crisol_hooks::{
    ModuleRoute, RouteAnswer, RouteAttemptKey, RouteAttemptLimit, RouteContract, RouteMethod,
    RouteRequest, RouteResponse,
};
use crisol_module_base::services::ConfigParameters;
use crisol_orm::{Environment, OrmError};
use serde_json::{Value as Json, json};
use subtle::ConstantTimeEq;

use crate::services::SmsDeliveryStatus;

pub struct SmsStatusRoute;

impl SmsStatusRoute {
    pub const PATH: &'static str = "/sms/status";
    pub const TOKEN_PARAMETER: &'static str = "sms.status_token";
    pub const TOKEN_QUERY: &'static str = "token";
    pub const BY_ADDRESS: RouteAttemptLimit = RouteAttemptLimit {
        name: "sms.status_by_address",
        key: RouteAttemptKey::ClientAddress,
        attempts: 600,
        window: Duration::from_secs(60),
    };

    fn statuses(body: &Json) -> Vec<(String, String)> {
        let entries = match body.get("statuses") {
            Some(Json::Array(entries)) => entries.clone(),
            _ => match body {
                Json::Array(entries) => entries.clone(),
                Json::Object(_) => vec![body.clone()],
                _ => Vec::new(),
            },
        };
        entries
            .iter()
            .filter_map(|entry| {
                Some((
                    entry.get("uuid")?.as_str()?.to_owned(),
                    entry.get("state")?.as_str()?.to_owned(),
                ))
            })
            .collect()
    }
}

impl ModuleRoute for SmsStatusRoute {
    fn method(&self) -> RouteMethod {
        RouteMethod::Post
    }

    fn path(&self) -> &'static str {
        Self::PATH
    }

    fn summary(&self) -> &'static str {
        "Delivery reports of the SMS gateway"
    }

    fn contract(&self) -> RouteContract {
        RouteContract::new(
            Some(json!({
                "type": "object",
                "required": ["statuses"],
                "properties": {
                    "statuses": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "required": ["uuid", "state"],
                            "properties": {
                                "uuid": { "type": "string", "description": "The id the message was sent with ({{id}} in the gateway template)" },
                                "state": { "type": "string", "description": "delivered, failed, undelivered, rejected or expired" }
                            }
                        }
                    }
                }
            })),
            RouteAnswer::Json(json!({
                "type": "object",
                "required": ["updated"],
                "properties": { "updated": { "type": "integer" } }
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
            environment
                .as_superuser(async |environment| {
                    let expected = ConfigParameters::get_str(environment, Self::TOKEN_PARAMETER)
                        .await?
                        .unwrap_or_default();
                    let given = request
                        .query
                        .get(Self::TOKEN_QUERY)
                        .cloned()
                        .unwrap_or_default();
                    if expected.is_empty()
                        || !bool::from(expected.as_bytes().ct_eq(given.as_bytes()))
                    {
                        return Ok(RouteResponse::Refused(
                            "The delivery report token is not valid.".to_owned(),
                        ));
                    }
                    let mut updated = 0;
                    for (uuid, state) in Self::statuses(&request.body) {
                        if SmsDeliveryStatus::apply(environment, &uuid, &state).await? {
                            updated += 1;
                        }
                    }
                    Ok(RouteResponse::Json(json!({ "updated": updated })))
                })
                .await
        })
    }
}
