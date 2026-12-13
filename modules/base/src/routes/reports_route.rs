use crisol_core::{BoxFuture, Domain, FieldValues, Order, StoredDomain, Value};
use crisol_hooks::{
    ModuleRoute, RouteAccess, RouteAnswer, RouteContract, RouteMethod, RouteRequest, RouteResponse,
};
use crisol_loader::ReflectedModel;
use crisol_orm::{Environment, ExternalIdentifierStore, Operation, OrmError, SearchOptions};
use serde_json::{Value as Json, json};

use crate::models::ReportAction;

pub struct ReportsRoute;

impl ReportsRoute {
    pub const PATH: &'static str = "/reports";
    const REPORT_BINDING: &'static str = "report";

    async fn answer(
        environment: &mut Environment,
        request: &RouteRequest,
    ) -> Result<RouteResponse, OrmError> {
        let Some(model) = request.query.get("model").cloned() else {
            return Ok(RouteResponse::BadRequest("`model` is missing".to_owned()));
        };
        let ids = match Self::ids(request.query.get("ids").map_or("", String::as_str)) {
            Ok(ids) => ids,
            Err(message) => return Ok(RouteResponse::BadRequest(message)),
        };
        if !Self::may_print(environment, &model).await? {
            return Ok(RouteResponse::Json(json!([])));
        }
        let reports = environment
            .as_superuser(async |environment| Self::bound_reports(environment, &model).await)
            .await?;
        let report_ids: Vec<i64> = reports
            .iter()
            .filter_map(|report| report.get("id").and_then(Value::as_integer))
            .collect();
        let xml_ids =
            ExternalIdentifierStore::identifiers_of(environment, ReportAction::NAME, &report_ids)
                .await?;
        let mut listed = Vec::with_capacity(reports.len());
        for report in reports {
            let id = report
                .get("id")
                .and_then(Value::as_integer)
                .unwrap_or_default();
            let groups = match report.get("group_ids") {
                Some(Value::Ids(groups)) => groups.clone(),
                _ => Vec::new(),
            };
            if !groups.is_empty() && !groups.iter().any(|group| request.group_ids.contains(group)) {
                continue;
            }
            let domain = report
                .get("domain")
                .and_then(Value::as_text)
                .map(StoredDomain::parse)
                .transpose()?
                .filter(|domain| !domain.is_everything());
            if let Some(domain) = domain
                && !ids.is_empty()
                && !Self::all_match(environment, &model, &domain, &ids).await?
            {
                continue;
            }
            listed.push(json!({
                "id": id,
                "xml_id": xml_ids.get(&id).map_or(Json::Bool(false), |xml_id| json!(xml_id)),
                "name": report.get("name").map(Value::to_json),
                "report_name": report.get("report_name").map(Value::to_json),
                "report_type": report.get("report_type").map(Value::to_json),
                "multi": report.get("multi") == Some(&Value::Boolean(true)),
            }));
        }
        Ok(RouteResponse::Json(Json::Array(listed)))
    }

    fn ids(text: &str) -> Result<Vec<i64>, String> {
        text.split(',')
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .map(|id| id.parse().map_err(|_| format!("`{id}` is not a record id")))
            .collect()
    }

    async fn may_print(environment: &mut Environment, model: &str) -> Result<bool, OrmError> {
        if environment.registry().model(model).is_err() {
            return Ok(false);
        }
        Ok(environment
            .access_rule(model, &Operation::Print)
            .await?
            .is_none_or(|rule| rule.allowed))
    }

    async fn bound_reports(
        environment: &mut Environment,
        model: &str,
    ) -> Result<Vec<FieldValues>, OrmError> {
        let models = environment
            .search(
                ReflectedModel::NAME,
                &Domain::equal("model", json!(model)),
                &SearchOptions::new().limit(1),
            )
            .await?;
        let Some(model_id) = models.ids().first().copied() else {
            return Ok(Vec::new());
        };
        let domain = Domain::equal("binding_model_id", json!(model_id))
            .and(Domain::equal("binding_type", json!(Self::REPORT_BINDING)));
        environment
            .search_read(
                ReportAction::NAME,
                &domain,
                &[
                    "name",
                    "report_name",
                    "report_type",
                    "multi",
                    "group_ids",
                    "domain",
                ],
                &SearchOptions::new().order(Order::by("name").then_by("id")),
            )
            .await
    }

    async fn all_match(
        environment: &mut Environment,
        model: &str,
        domain: &StoredDomain,
        ids: &[i64],
    ) -> Result<bool, OrmError> {
        let domain = domain.domain()?.and(Domain::is_in("id", json!(ids)));
        let count = environment
            .search_count(model, &domain, &SearchOptions::new())
            .await?;
        Ok(usize::try_from(count).is_ok_and(|count| count == ids.len()))
    }
}

impl ModuleRoute for ReportsRoute {
    fn method(&self) -> RouteMethod {
        RouteMethod::Get
    }

    fn path(&self) -> &'static str {
        Self::PATH
    }

    fn summary(&self) -> &'static str {
        "The reports of the Print menu of a model"
    }

    fn access(&self) -> RouteAccess {
        RouteAccess::User
    }

    fn contract(&self) -> RouteContract {
        let text_or_false = json!({ "oneOf": [{ "type": "string" }, { "const": false }] });
        RouteContract::new(
            Some(json!({
                "type": "object",
                "required": ["model"],
                "properties": {
                    "model": { "type": "string", "description": "The model of the records" },
                    "ids": { "type": "string", "description": "Record ids, comma separated: only reports whose domain they match" }
                }
            })),
            RouteAnswer::Json(json!({
                "type": "array",
                "items": {
                    "type": "object", "required": ["id", "xml_id", "name", "report_name", "report_type", "multi"],
                    "properties": {
                        "id": { "type": "integer" }, "xml_id": text_or_false, "name": { "type": "string" },
                        "report_name": { "type": "string" }, "report_type": { "type": "string", "example": "qweb-pdf" },
                        "multi": { "type": "boolean" }
                    }
                }
            })),
        )
        .refusing(&[400])
    }

    fn handle<'a>(
        &'a self,
        environment: &'a mut Environment,
        request: &'a RouteRequest,
    ) -> BoxFuture<'a, Result<RouteResponse, OrmError>> {
        Box::pin(Self::answer(environment, request))
    }
}
