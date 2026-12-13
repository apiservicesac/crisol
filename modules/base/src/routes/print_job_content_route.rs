use crisol_core::{BoxFuture, CrisolError, Value};
use crisol_hooks::{
    ModuleRoute, RouteAccess, RouteAnswer, RouteContract, RouteFile, RouteMethod, RouteRequest,
    RouteResponse,
};
use crisol_orm::{Environment, OrmError};
use serde_json::json;

use crate::services::PrintJobs;

pub struct PrintJobContentRoute;

impl PrintJobContentRoute {
    pub const PATH: &'static str = "/reports/jobs/{id}/content";

    async fn answer(
        environment: &mut Environment,
        request: &RouteRequest,
    ) -> Result<RouteResponse, OrmError> {
        let job_id = request.path_integer("id").unwrap_or_default();
        let user_id = request.user_id.unwrap_or_default();
        let Some((_, file)) = PrintJobs::of_user(environment, job_id, user_id).await? else {
            return Ok(RouteResponse::NotFound(format!("No print job {job_id}")));
        };
        let Some(file) = file else {
            return Ok(RouteResponse::NotFound(
                "The file is not ready yet".to_owned(),
            ));
        };
        let text = |field_name: &str| {
            file.get(field_name)
                .and_then(Value::as_text)
                .unwrap_or_default()
                .to_owned()
        };
        let store = environment
            .services()
            .attachment_store
            .clone()
            .ok_or_else(|| CrisolError::Internal("no attachment store".to_owned()))?;
        Ok(RouteResponse::File(RouteFile {
            content: store.load(&text("checksum")).await?,
            mimetype: text("mimetype"),
            file_name: text("name"),
            download: true,
        }))
    }
}

impl ModuleRoute for PrintJobContentRoute {
    fn method(&self) -> RouteMethod {
        RouteMethod::Get
    }

    fn path(&self) -> &'static str {
        Self::PATH
    }

    fn summary(&self) -> &'static str {
        "The file a print job made"
    }

    fn access(&self) -> RouteAccess {
        RouteAccess::User
    }

    fn contract(&self) -> RouteContract {
        RouteContract::new(None, RouteAnswer::File { accepted: None })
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
