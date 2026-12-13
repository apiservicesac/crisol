use axum::Json;
use axum::extract::{Multipart, Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use crisol_core::{FieldValues, Value};
use crisol_orm::{Attachment, AttachmentKind, Environment, ModelSchema, Operation};
use crisol_security::Capability;
use crisol_transport::MimeSniffer;
use serde_json::json;
use subtle::ConstantTimeEq;

use crate::content::{ContentResponse, UploadForm};
use crate::request_scope::RequestScope;
use crate::requests::ContentQuery;
use crate::responses::RecordSerializer;
use crate::{ApiError, ApiResult, ServerState};

pub(crate) struct AttachmentEndpoints;

impl AttachmentEndpoints {
    pub(crate) const UPLOAD_FIELDS: [&'static str; 7] = [
        "name",
        "mimetype",
        "file_size",
        "checksum",
        "res_model",
        "res_id",
        "type",
    ];
    const CONTENT_FIELDS: [&'static str; 6] =
        ["name", "type", "url", "checksum", "public", "access_token"];
    const SAFE_TEXT: &'static str = MimeSniffer::PLAIN_TEXT;

    pub(crate) async fn upload(
        State(state): State<ServerState>,
        mut scope: RequestScope,
        multipart: Multipart,
    ) -> ApiResult {
        scope.ensure(Attachment::NAME, &Operation::Create).await?;
        let form = UploadForm::read(multipart, state.max_upload_bytes).await?;
        if form.files.is_empty() {
            return Err(ApiError::bad_request("send at least one `file` part"));
        }
        let target = Self::target(&form)?;
        let company_id = match &target {
            Some((model, id)) => {
                scope.ensure(model, &Operation::Write).await?;
                scope
                    .environment
                    .ensure_operation(model, &Operation::Write, &[*id])
                    .await?;
                Self::record_company(&mut scope.environment, model, *id).await?
            }
            None => None,
        };
        let may_serve_active = scope
            .user
            .has_capability(scope.environment.registry(), Capability::SettingsAdmin);
        let mut rows = Vec::with_capacity(form.files.len());
        for file in &form.files {
            let checksum = state.attachment_store.store(&file.content).await?;
            let mut mimetype = MimeSniffer::detect(&file.content, Some(&file.name));
            if MimeSniffer::runs_in_browser(mimetype) && !may_serve_active {
                mimetype = Self::SAFE_TEXT;
            }
            let mut row = FieldValues::new()
                .with("name", file.name.as_str())
                .with("type", AttachmentKind::Binary)
                .with("checksum", checksum)
                .with(
                    "file_size",
                    i64::try_from(file.content.len()).unwrap_or(i64::MAX),
                )
                .with("mimetype", mimetype);
            if let Some((model, id)) = &target {
                row = row.with("res_model", model.as_str()).with("res_id", *id);
            }
            if let Some(company_id) = company_id {
                row = row.with("company_id", company_id);
            }
            if let Some(description) = form.field("description") {
                row = row.with("description", description);
            }
            rows.push(row);
        }
        let created = scope
            .environment
            // Users cannot write the content fields; access to the record was checked above.
            .as_superuser(async |environment| environment.create(Attachment::NAME, rows).await)
            .await;
        let created = created?;
        let records = created
            .read(&mut scope.environment, &Self::UPLOAD_FIELDS)
            .await?;
        let registry = state.registry.current();
        let schema = registry.model(Attachment::NAME)?;
        let attachments =
            RecordSerializer::serialize(&mut scope.environment, schema, &records).await?;
        scope.commit().await?;
        Ok(Json(json!({ "attachments": attachments })))
    }

    // Links redirect only within a session, so the server never sends a stranger elsewhere.
    pub(crate) async fn content(
        State(state): State<ServerState>,
        Path(id): Path<i64>,
        Query(query): Query<ContentQuery>,
        headers: HeaderMap,
    ) -> Result<Response, ApiError> {
        let (environment, attachment, logged_in) = match RequestScope::open(&state, &headers).await
        {
            Ok(mut scope) => {
                let attachment = scope
                    .environment
                    .as_superuser(async |environment| Self::attachment(environment, id).await)
                    .await;
                let attachment = attachment?;
                if !Self::token_matches(&attachment, &query) {
                    scope
                        .environment
                        .browse(Attachment::NAME, vec![id])
                        .read(&mut scope.environment, &[ModelSchema::ID])
                        .await
                        .map_err(|_| Self::unavailable())?;
                }
                (scope.environment, attachment, true)
            }
            Err(error) if error.status == StatusCode::UNAUTHORIZED => {
                let mut environment = state.begin_environment().await?;
                let Ok(attachment) = Self::attachment(&mut environment, id).await else {
                    return Err(error);
                };
                let public = attachment.get("public") == Some(&Value::Boolean(true));
                if !public && !Self::token_matches(&attachment, &query) {
                    return Err(error);
                }
                (environment, attachment, false)
            }
            Err(error) => return Err(error),
        };
        environment.rollback().await?;
        let text = |field: &str| attachment.get(field).and_then(Value::as_text);
        if text("type") == Some(AttachmentKind::Url.code()) {
            return match text("url") {
                _ if !logged_in => Err(ApiError::not_authenticated()),
                Some(url) if url.starts_with("https://") || url.starts_with("http://") => {
                    Ok(Redirect::to(url).into_response())
                }
                _ => Err(ApiError::not_found("the attachment has no web address")),
            };
        }
        let checksum = text("checksum")
            .ok_or_else(|| ApiError::not_found("the attachment has no content"))?
            .to_owned();
        let name = text("name").unwrap_or_default().to_owned();
        let content = state.attachment_store.load(&checksum).await?;
        let mimetype = MimeSniffer::detect(&content, Some(&name));
        Ok(ContentResponse {
            content,
            mimetype: mimetype.to_owned(),
            etag: checksum,
            file_name: name,
            download: query.download,
            immutable: query.unique.is_some(),
        }
        .respond(&headers))
    }

    fn target(form: &UploadForm) -> Result<Option<(String, i64)>, ApiError> {
        match (form.field("res_model"), form.field("res_id")) {
            (None, None) => Ok(None),
            (Some(model), Some(id)) => {
                let id = id
                    .parse::<i64>()
                    .map_err(|_| ApiError::bad_request("`res_id` must be a record id"))?;
                Ok(Some((model.to_owned(), id)))
            }
            _ => Err(ApiError::bad_request(
                "`res_model` and `res_id` are given together",
            )),
        }
    }

    async fn record_company(
        environment: &mut Environment,
        model: &str,
        id: i64,
    ) -> Result<Option<i64>, ApiError> {
        let registry = environment.registry().clone();
        let Some(company_field) = registry.model(model)?.company_field().map(str::to_owned) else {
            return Ok(None);
        };
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(model, vec![id])
                    .read(environment, &[company_field.as_str()])
                    .await
            })
            .await;
        let rows = rows?;
        Ok(rows
            .first()
            .and_then(|row| row.get(&company_field))
            .and_then(Value::as_integer))
    }

    async fn attachment(environment: &mut Environment, id: i64) -> Result<FieldValues, ApiError> {
        let mut rows = environment
            .browse(Attachment::NAME, vec![id])
            .read(environment, &Self::CONTENT_FIELDS)
            .await?;
        rows.pop().ok_or_else(Self::unavailable)
    }

    fn unavailable() -> ApiError {
        ApiError::not_found("The attachment does not exist or you cannot read it")
    }

    fn token_matches(attachment: &FieldValues, query: &ContentQuery) -> bool {
        match (
            attachment.get("access_token").and_then(Value::as_text),
            query.access_token.as_deref(),
        ) {
            (Some(token), Some(given)) => {
                !token.is_empty() && bool::from(token.as_bytes().ct_eq(given.as_bytes()))
            }
            _ => false,
        }
    }
}
