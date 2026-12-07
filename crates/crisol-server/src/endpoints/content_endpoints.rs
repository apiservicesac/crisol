use axum::Json;
use axum::extract::{Multipart, Path, Query, State};
use axum::http::HeaderMap;
use axum::response::Response;
use crisol_core::Value;
use crisol_transport::MimeSniffer;
use serde_json::{Value as JsonValue, json};

use crate::content::{ContentResponse, RecordFieldContent, UploadForm};
use crate::request_scope::RequestScope;
use crate::requests::ContentQuery;
use crate::{ApiError, ServerState};

/// `POST /api/v1/content` stores a file for a binary or image field and
/// answers its reference, which a create or write then sets on the field;
/// `GET /api/v1/content/{model}/{id}/{field}` serves the content of a field.
pub(crate) struct ContentEndpoints;

impl ContentEndpoints {
    pub(crate) async fn upload(
        State(state): State<ServerState>,
        headers: HeaderMap,
        multipart: Multipart,
    ) -> Result<Json<JsonValue>, ApiError> {
        let scope = RequestScope::open(&state, &headers).await?;
        let form = UploadForm::read(multipart, state.max_upload_bytes).await?;
        let [file] = form.files.as_slice() else {
            return Err(ApiError::bad_request("send exactly one `file` part"));
        };
        let checksum = state.attachment_store.store(&file.content).await?;
        let mimetype = MimeSniffer::detect(&file.content, Some(&file.name));
        scope.commit().await?;
        Ok(Json(json!({
            "checksum": checksum,
            "name": file.name,
            "mimetype": mimetype,
            "file_size": file.content.len(),
        })))
    }

    pub(crate) async fn download(
        State(state): State<ServerState>,
        Path((model, id, field_name)): Path<(String, i64, String)>,
        Query(query): Query<ContentQuery>,
        headers: HeaderMap,
    ) -> Result<Response, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let registry = state.registry.current();
        let schema = registry.model(&model)?;
        let field = RecordFieldContent::field(schema, &field_name)?;
        let other_fields: Vec<&str> = query.filename_field.as_deref().into_iter().collect();
        let record = RecordFieldContent::read(&mut scope, schema, id, field, &other_fields).await?;
        scope.commit().await?;
        let reference = record
            .reference
            .ok_or_else(|| ApiError::not_found(format!("`{model}.{field_name}` is empty")))?;
        let file_name = query
            .filename_field
            .as_deref()
            .and_then(|name| record.values.get(name))
            .and_then(Value::as_text)
            .filter(|name| !name.is_empty())
            .map_or_else(|| field_name.clone(), str::to_owned);
        let content = state.attachment_store.load(&reference).await?;
        Ok(ContentResponse {
            mimetype: MimeSniffer::detect(&content, Some(&file_name)).to_owned(),
            content,
            etag: reference,
            file_name,
            download: query.download,
            immutable: query.unique.is_some(),
        }
        .respond(&headers))
    }
}
