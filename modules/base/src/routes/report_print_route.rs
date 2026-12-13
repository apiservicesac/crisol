use crisol_core::BoxFuture;
use crisol_hooks::{
    ModuleRoute, RouteAccess, RouteAnswer, RouteContract, RouteFile, RouteMethod, RouteRequest,
    RouteResponse,
};
use crisol_orm::{Environment, OrmError};
use serde_json::{Value as Json, json};

use crate::services::{PrintedReport, ReportPrinting};

pub struct ReportPrintRoute;

impl ReportPrintRoute {
    pub const PATH: &'static str = "/reports/print";

    async fn answer(
        environment: &mut Environment,
        request: &RouteRequest,
    ) -> Result<RouteResponse, OrmError> {
        let ids: Vec<i64> = request.body["ids"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Json::as_i64)
            .collect();
        if ids.is_empty() {
            return Ok(RouteResponse::BadRequest(
                "`ids` names no record".to_owned(),
            ));
        }
        let report = request.body_text("report");
        let converter = request.body_text("converter");
        Ok(
            match ReportPrinting::print(environment, report, converter, &ids).await? {
                PrintedReport::Queued { job_id } => {
                    RouteResponse::Accepted(json!({ "job_id": job_id }))
                }
                PrintedReport::File(output) => RouteResponse::File(RouteFile {
                    content: output.content,
                    mimetype: output.mimetype,
                    file_name: output.filename,
                    download: request.body["download"] == Json::Bool(true),
                }),
            },
        )
    }
}

impl ModuleRoute for ReportPrintRoute {
    fn method(&self) -> RouteMethod {
        RouteMethod::Post
    }

    fn path(&self) -> &'static str {
        Self::PATH
    }

    fn summary(&self) -> &'static str {
        "Print records with a report (its external identifier or report_name)"
    }

    fn access(&self) -> RouteAccess {
        RouteAccess::User
    }

    fn contract(&self) -> RouteContract {
        RouteContract::new(
            Some(json!({
                "type": "object",
                "required": ["report", "converter", "ids"],
                "properties": {
                    "report": { "type": "string" },
                    "converter": { "type": "string", "enum": ["pdf", "html"] },
                    "ids": { "type": "array", "items": { "type": "integer" } },
                    "download": { "type": "boolean", "description": "Content-Disposition: attachment" }
                }
            })),
            RouteAnswer::File {
                accepted: Some(json!({
                    "type": "object", "required": ["job_id"],
                    "properties": { "job_id": { "type": "integer" } },
                    "description": "More than 20 records as PDF: a job prints them"
                })),
            },
        )
        .refusing(&[404, 422])
    }

    fn handle<'a>(
        &'a self,
        environment: &'a mut Environment,
        request: &'a RouteRequest,
    ) -> BoxFuture<'a, Result<RouteResponse, OrmError>> {
        Box::pin(Self::answer(environment, request))
    }
}
