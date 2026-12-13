use crisol_core::typed::Selection;
use crisol_core::{BoxFuture, Value};
use crisol_hooks::{
    ModuleRoute, RouteAccess, RouteAnswer, RouteContract, RouteMethod, RouteRequest, RouteResponse,
};
use crisol_jobs::JobState;
use crisol_orm::{Environment, OrmError};
use serde_json::json;

use crate::services::PrintJobs;

pub struct PrintJobRoute;

impl PrintJobRoute {
    pub const PATH: &'static str = "/reports/jobs/{id}";

    async fn answer(
        environment: &mut Environment,
        request: &RouteRequest,
    ) -> Result<RouteResponse, OrmError> {
        let job_id = request.path_integer("id").unwrap_or_default();
        let user_id = request.user_id.unwrap_or_default();
        let Some((job, file)) = PrintJobs::of_user(environment, job_id, user_id).await? else {
            return Ok(RouteResponse::NotFound(format!("No print job {job_id}")));
        };
        Ok(RouteResponse::Json(json!({
            "state": job.get("state").map(Value::to_json),
            "error": job.get("error").map(Value::to_json),
            "ready": file.is_some(),
        })))
    }
}

impl ModuleRoute for PrintJobRoute {
    fn method(&self) -> RouteMethod {
        RouteMethod::Get
    }

    fn path(&self) -> &'static str {
        Self::PATH
    }

    fn summary(&self) -> &'static str {
        "The state of a print job of the user"
    }

    fn access(&self) -> RouteAccess {
        RouteAccess::User
    }

    fn contract(&self) -> RouteContract {
        let states: Vec<&str> = JobState::VARIANTS
            .iter()
            .map(|state| state.code())
            .collect();
        RouteContract::new(
            None,
            RouteAnswer::Json(json!({
                "type": "object", "required": ["state", "error", "ready"],
                "properties": {
                    "state": { "type": "string", "enum": states },
                    "error": { "oneOf": [{ "type": "string" }, { "const": false }] },
                    "ready": { "type": "boolean" }
                }
            })),
        )
        .with_path_parameter("id", json!({ "type": "integer" }))
        .refusing(&[404])
    }

    fn handle<'a>(
        &'a self,
        environment: &'a mut Environment,
        request: &'a RouteRequest,
    ) -> BoxFuture<'a, Result<RouteResponse, OrmError>> {
        Box::pin(Self::answer(environment, request))
    }
}
