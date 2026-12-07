use axum::Json;
use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use crisol_core::{Domain, DomainOperator, DomainParser, FieldValues, Value};
use crisol_loader::ExternalIdentifierStore;
use crisol_orm::{Environment, SearchOptions};
use serde_json::{Value as JsonValue, json};

use crate::content::{ContentDisposition, ContentResponse};
use crate::request_scope::RequestScope;
use crate::requests::ReportQuery;
use crate::{ApiError, ServerState};

/// The Print menu and its files (Odoo's `/report/<converter>/<name>`):
/// `GET /api/v1/reports?model=&ids=` lists the reports bound to a model that
/// the user may print, `GET /api/v1/report/{pdf|html}/{report}?ids=` prints
/// records with one, found by external identifier or `report_name`. Many
/// records print in a job: the answer is then `202 {"job_id"}`, and
/// `GET /api/v1/report/jobs/{id}` tells when the file of
/// `GET /api/v1/report/jobs/{id}/content` is ready, to the user who asked.
pub(crate) struct ReportEndpoints;

impl ReportEndpoints {
    pub(crate) const REPORT_MODEL: &'static str = "ir.actions.report";
    pub(crate) const MODEL_MODEL: &'static str = "ir.model";
    pub(crate) const RENDER_METHOD: &'static str = "render_report";
    pub(crate) const PRINT: &'static str = "print";
    pub(crate) const JOB_MODEL: &'static str = "crisol.job";
    pub(crate) const ATTACHMENT_MODEL: &'static str = "ir.attachment";

    pub(crate) async fn list(
        State(state): State<ServerState>,
        Query(query): Query<ReportQuery>,
        headers: HeaderMap,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let model = query
            .model
            .clone()
            .ok_or_else(|| ApiError::bad_request("`model` is missing"))?;
        let ids = query.ids()?;
        if !scope.may(&model, Self::PRINT).await? {
            scope.commit().await?;
            return Ok(Json(json!([])));
        }
        let environment = &mut scope.environment;
        let reports = environment
            .as_superuser(async |environment| Self::bound_reports(environment, &model).await)
            .await;
        let reports = reports?;
        let report_ids: Vec<i64> = reports
            .iter()
            .filter_map(|report| report.get("id").and_then(Value::as_integer))
            .collect();
        let xml_ids =
            ExternalIdentifierStore::names_of(environment, Self::REPORT_MODEL, &report_ids).await?;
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
            if !groups.is_empty()
                && !groups
                    .iter()
                    .any(|group| scope.user.group_ids.contains(group))
            {
                continue;
            }
            let domain = report
                .get("domain")
                .and_then(Value::as_text)
                .filter(|domain| !domain.trim().is_empty() && domain.trim() != "[]");
            if let Some(domain) = domain
                && !ids.is_empty()
                && !Self::all_match(&mut scope, &model, domain, &ids).await?
            {
                continue;
            }
            listed.push(json!({
                "id": id,
                "xml_id": xml_ids.get(&id).cloned().map_or(JsonValue::Bool(false), JsonValue::from),
                "name": report.get("name").map(Value::to_json),
                "report_name": report.get("report_name").map(Value::to_json),
                "report_type": report.get("report_type").map(Value::to_json),
                "multi": report.get("multi") == Some(&Value::Boolean(true)),
            }));
        }
        scope.commit().await?;
        Ok(Json(JsonValue::Array(listed)))
    }

    pub(crate) async fn print(
        State(state): State<ServerState>,
        Path((converter, report)): Path<(String, String)>,
        Query(query): Query<ReportQuery>,
        headers: HeaderMap,
    ) -> Result<Response, ApiError> {
        let ids = query.ids()?;
        if ids.is_empty() {
            return Err(ApiError::bad_request("`ids` names no record"));
        }
        let mut scope = RequestScope::open(&state, &headers).await?;
        let environment = &mut scope.environment;
        let printed = environment
            .browse(Self::REPORT_MODEL, Vec::new())
            .call(
                environment,
                Self::RENDER_METHOD,
                json!({"report": report, "converter": converter, "ids": ids}),
            )
            .await?;
        scope.commit().await?;
        if let Some(job_id) = printed["job_id"].as_i64() {
            return Ok((StatusCode::ACCEPTED, Json(json!({"job_id": job_id}))).into_response());
        }
        let content = STANDARD
            .decode(printed["content"].as_str().unwrap_or_default())
            .map_err(|error| ApiError::internal(error.to_string()))?;
        let mimetype = printed["mimetype"].as_str().unwrap_or("application/pdf");
        let filename = printed["filename"].as_str().unwrap_or("report");
        Ok(Self::file(content, mimetype, filename, query.download))
    }

    /// The state of a print job: `{"state", "error", "ready"}`.
    pub(crate) async fn job(
        State(state): State<ServerState>,
        Path(job_id): Path<i64>,
        headers: HeaderMap,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let (job, file) = Self::job_file(&mut scope, job_id).await?;
        scope.commit().await?;
        Ok(Json(json!({
            "state": job.get("state").map(Value::to_json),
            "error": job.get("error").map(Value::to_json),
            "ready": file.is_some(),
        })))
    }

    /// The file a print job made.
    pub(crate) async fn job_content(
        State(state): State<ServerState>,
        Path(job_id): Path<i64>,
        headers: HeaderMap,
    ) -> Result<Response, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let (_, file) = Self::job_file(&mut scope, job_id).await?;
        scope.commit().await?;
        let file =
            file.ok_or_else(|| ApiError::not_found("The file is not ready yet".to_owned()))?;
        let text = |field: &str| {
            file.get(field)
                .and_then(Value::as_text)
                .unwrap_or_default()
                .to_owned()
        };
        let content = state.attachment_store.load(&text("checksum")).await?;
        Ok(Self::file(content, &text("mimetype"), &text("name"), true))
    }

    /// The job (only to the user it prints for) and its file once it is there.
    async fn job_file(
        scope: &mut RequestScope,
        job_id: i64,
    ) -> Result<(FieldValues, Option<FieldValues>), ApiError> {
        let user_id = scope.user.user_id;
        let environment = &mut scope.environment;
        let found = environment
            .as_superuser(async |environment| Self::read_job(environment, job_id).await)
            .await;
        let (job, file) = found?;
        if job.get("user_id").and_then(Value::as_integer) != Some(user_id) {
            return Err(ApiError::not_found(format!("No print job {job_id}")));
        }
        Ok((job, file))
    }

    async fn read_job(
        environment: &mut Environment,
        job_id: i64,
    ) -> Result<(FieldValues, Option<FieldValues>), ApiError> {
        let job = environment
            .browse(Self::JOB_MODEL, vec![job_id])
            .read(environment, &["state", "error", "user_id", "handler"])
            .await
            .map_err(|_| ApiError::not_found(format!("No print job {job_id}")))?
            .into_iter()
            .next()
            .ok_or_else(|| ApiError::not_found(format!("No print job {job_id}")))?;
        let domain =
            Domain::condition("res_model", DomainOperator::Equal, json!(Self::JOB_MODEL)).and(
                Domain::condition("res_id", DomainOperator::Equal, json!(job_id)),
            );
        let file = environment
            .search_read(
                Self::ATTACHMENT_MODEL,
                &domain,
                &["name", "mimetype", "checksum"],
                &SearchOptions::new().limit(1),
            )
            .await?
            .into_iter()
            .next();
        Ok((job, file))
    }

    fn file(content: Vec<u8>, mimetype: &str, filename: &str, download: bool) -> Response {
        let disposition = if download {
            ContentDisposition::ATTACHMENT
        } else {
            ContentDisposition::INLINE
        };
        let mut response = (StatusCode::OK, Body::from(content)).into_response();
        let response_headers = response.headers_mut();
        for (name, value) in [
            (header::CONTENT_TYPE, mimetype.to_owned()),
            (
                header::CONTENT_DISPOSITION,
                ContentDisposition::header(disposition, filename),
            ),
            (header::CACHE_CONTROL, "no-store".to_owned()),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
            (
                header::CONTENT_SECURITY_POLICY,
                ContentResponse::SANDBOX_POLICY.to_owned(),
            ),
        ] {
            if let Ok(value) = HeaderValue::from_str(&value) {
                response_headers.insert(name, value);
            }
        }
        response
    }

    async fn bound_reports(
        environment: &mut Environment,
        model: &str,
    ) -> Result<Vec<FieldValues>, ApiError> {
        let models = environment
            .search(
                Self::MODEL_MODEL,
                &Domain::condition("model", DomainOperator::Equal, json!(model)),
                &SearchOptions::new().limit(1),
            )
            .await?;
        let Some(model_id) = models.ids().first().copied() else {
            return Ok(Vec::new());
        };
        let domain =
            Domain::condition("binding_model_id", DomainOperator::Equal, json!(model_id)).and(
                Domain::condition("binding_type", DomainOperator::Equal, json!("report")),
            );
        Ok(environment
            .search_read(
                Self::REPORT_MODEL,
                &domain,
                &[
                    "name",
                    "report_name",
                    "report_type",
                    "multi",
                    "group_ids",
                    "domain",
                ],
                &SearchOptions::new().order("name, id"),
            )
            .await?)
    }

    /// Whether every record matches a report's JSON domain.
    async fn all_match(
        scope: &mut RequestScope,
        model: &str,
        domain: &str,
        ids: &[i64],
    ) -> Result<bool, ApiError> {
        let parsed: JsonValue = serde_json::from_str(domain)
            .map_err(|error| ApiError::bad_request(format!("invalid report domain: {error}")))?;
        let domain = DomainParser::parse(&parsed)?.and(Domain::condition(
            "id",
            DomainOperator::In,
            json!(ids),
        ));
        let count = scope.environment.search_count(model, &domain).await?;
        Ok(count == ids.len() as i64)
    }
}
