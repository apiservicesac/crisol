use crisol_core::{BoxFuture, Domain, Value};
use crisol_hooks::{
    ModuleRoute, RouteAnswer, RouteAttemptKey, RouteAttemptLimit, RouteContract, RouteFile,
    RouteMethod, RouteRequest, RouteResponse,
};
use crisol_module_base::models::ReportAction;
use crisol_module_base::services::ReportRenderer;
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::json;
use std::time::Duration;

use crate::services::PortalAccess;

pub struct PortalDocumentRoute;

impl PortalDocumentRoute {
    pub const PATH: &'static str = "/portal/document/{model}/{id}";
    pub const BY_ADDRESS: RouteAttemptLimit = RouteAttemptLimit {
        name: "portal.document_by_address",
        key: RouteAttemptKey::ClientAddress,
        attempts: 120,
        window: Duration::from_secs(60),
    };

    async fn report(
        environment: &mut Environment,
        model: &str,
    ) -> Result<Option<String>, OrmError> {
        let rows = environment
            .search_read(
                ReportAction::NAME,
                &Domain::equal("model", json!(model)),
                &["report_name"],
                &SearchOptions::new().limit(1),
            )
            .await?;
        Ok(rows
            .first()
            .and_then(|row| row.get("report_name"))
            .and_then(Value::as_text)
            .map(str::to_owned))
    }
}

impl ModuleRoute for PortalDocumentRoute {
    fn method(&self) -> RouteMethod {
        RouteMethod::Get
    }

    fn path(&self) -> &'static str {
        Self::PATH
    }

    fn summary(&self) -> &'static str {
        "A shared document, opened with its access token"
    }

    fn contract(&self) -> RouteContract {
        RouteContract::new(None, RouteAnswer::File { accepted: None })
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
            let model = request
                .path_parameters
                .get("model")
                .cloned()
                .unwrap_or_default();
            let id = request
                .path_parameters
                .get("id")
                .and_then(|id| id.parse::<i64>().ok())
                .unwrap_or_default();
            let token = request
                .query
                .get(PortalAccess::TOKEN_QUERY)
                .cloned()
                .unwrap_or_default();
            if !PortalAccess::grants(environment, &model, id, &token).await? {
                return Ok(RouteResponse::NotFound(
                    "This document does not exist or the link expired.".to_owned(),
                ));
            }
            environment
                .as_superuser(async |environment| {
                    let Some(report) = Self::report(environment, &model).await? else {
                        return Ok(RouteResponse::NotFound(
                            "This document has nothing to print.".to_owned(),
                        ));
                    };
                    let output = match ReportRenderer::render(
                        environment,
                        &report,
                        &[id],
                        ReportRenderer::PDF,
                    )
                    .await
                    {
                        Ok(output) => output,
                        Err(_) => {
                            ReportRenderer::render(
                                environment,
                                &report,
                                &[id],
                                ReportRenderer::HTML,
                            )
                            .await?
                        }
                    };
                    Ok(RouteResponse::File(RouteFile {
                        content: output.content,
                        mimetype: output.mimetype,
                        file_name: output.filename,
                        download: false,
                    }))
                })
                .await
        })
    }
}
