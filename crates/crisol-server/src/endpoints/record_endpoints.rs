use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use crisol_core::DomainParser;
use crisol_orm::{MethodExposure, Operation, SearchOptions};
use serde_json::{Value as JsonValue, json};

use crate::audit_recorder::AuditRecorder;
use crate::language_activation::LanguageActivation;
use crate::request_scope::RequestScope;
use crate::requests::ValuesReader;
use crate::requests::{
    CallRequest, CreateRequest, ExportRequest, IdsRequest, ImportRequest, NameSearchRequest,
    OnchangeRequest, ReadRequest, SearchReadRequest, WriteRequest,
};
use crate::responses::RecordSerializer;
use crate::{ApiError, FieldLabelCache, ModuleOperations, ServerState};

/// CRUD, name search and method calls on any model. The ORM enforces the
/// user's permissions; every change gets an audit entry.
pub(crate) struct RecordEndpoints;

impl RecordEndpoints {
    pub(crate) async fn search_read(
        State(state): State<ServerState>,
        Path(model): Path<String>,
        headers: HeaderMap,
        Json(request): Json<SearchReadRequest>,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let registry = state.registry.current();
        let schema = registry.model(&model)?;
        let domain = DomainParser::parse(&request.domain)?;
        request.context.apply(&mut scope.environment);
        let mut options = SearchOptions::new().limit(
            request
                .limit
                .unwrap_or(SearchReadRequest::MAX_LIMIT)
                .min(SearchReadRequest::MAX_LIMIT),
        );
        if let Some(order) = &request.order {
            options = options.order(order);
        }
        if let Some(offset) = request.offset {
            options = options.offset(offset);
        }
        let fields: Vec<&str> = request.fields.iter().map(String::as_str).collect();
        let records = scope
            .environment
            .search_read(&model, &domain, &fields, &options)
            .await?;
        let (total, total_limited) = match request.count_limit {
            Some(count_limit) => {
                let counted = scope
                    .environment
                    .search_count_with(
                        &model,
                        &domain,
                        &SearchOptions::new().count_limit(count_limit.max(0) + 1),
                    )
                    .await?;
                (counted.min(count_limit), counted > count_limit)
            }
            None => (
                scope.environment.search_count(&model, &domain).await?,
                false,
            ),
        };
        let records = RecordSerializer::serialize(&mut scope.environment, schema, &records).await?;
        scope.commit().await?;
        Ok(Json(json!({
            "records": records,
            "total": total,
            "total_limited": total_limited,
        })))
    }

    pub(crate) async fn read(
        State(state): State<ServerState>,
        Path(model): Path<String>,
        headers: HeaderMap,
        Json(request): Json<ReadRequest>,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let registry = state.registry.current();
        let schema = registry.model(&model)?;
        let fields: Vec<&str> = request.fields.iter().map(String::as_str).collect();
        let records = scope
            .environment
            .browse(&model, request.ids)
            .read(&mut scope.environment, &fields)
            .await?;
        let records = RecordSerializer::serialize(&mut scope.environment, schema, &records).await?;
        scope.commit().await?;
        Ok(Json(json!({ "records": records })))
    }

    pub(crate) async fn create(
        State(state): State<ServerState>,
        Path(model): Path<String>,
        headers: HeaderMap,
        Json(request): Json<CreateRequest>,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let registry = state.registry.current();
        let values = ValuesReader::read(registry.model(&model)?, &request.values)?;
        let created = scope
            .environment
            .create(&model, vec![values])
            .await
            .map_err(|error| {
                ApiError::from(error).localized(&state.translations, &scope.user.language)
            })?;
        AuditRecorder::record(
            &mut scope.environment,
            &model,
            created.ids(),
            "create",
            None,
            JsonValue::Object(request.values),
        )
        .await?;
        scope.commit().await?;
        Ok(Json(json!({ "id": created.ids()[0] })))
    }

    pub(crate) async fn write(
        State(state): State<ServerState>,
        Path(model): Path<String>,
        headers: HeaderMap,
        Json(request): Json<WriteRequest>,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let registry = state.registry.current();
        let values = ValuesReader::read(registry.model(&model)?, &request.values)?;
        let written_fields: Vec<&str> = values.field_names().collect();
        let records = scope.environment.browse(&model, request.ids.clone());
        let previous = records
            .read(&mut scope.environment, &written_fields)
            .await?;
        let activated =
            LanguageActivation::activated_by(&mut scope.environment, &model, &request.ids, &values)
                .await?;
        records
            .write(&mut scope.environment, values.clone())
            .await
            .map_err(|error| {
                ApiError::from(error).localized(&state.translations, &scope.user.language)
            })?;
        LanguageActivation::load_terms(&mut scope.environment, &state, &activated).await?;
        AuditRecorder::record_changes(&mut scope.environment, &model, &previous, &values).await?;
        scope.commit().await?;
        if !activated.is_empty() || FieldLabelCache::SOURCE_MODELS.contains(&model.as_str()) {
            state.field_labels.clear();
        }
        Ok(Json(json!({ "ok": true })))
    }

    /// The values computed fields take when a field of a form changes,
    /// without writing (Odoo's `onchange`).
    pub(crate) async fn onchange(
        State(state): State<ServerState>,
        Path(model): Path<String>,
        headers: HeaderMap,
        Json(request): Json<OnchangeRequest>,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let registry = state.registry.current();
        let schema = registry.model(&model)?;
        let values = ValuesReader::read_form(schema, &request.values)?;
        let changed = scope
            .environment
            .onchange(&model, values, request.field.as_deref())
            .await
            .map_err(|error| {
                ApiError::from(error).localized(&state.translations, &scope.user.language)
            })?;
        let mut serialized =
            RecordSerializer::serialize(&mut scope.environment, schema, &[changed]).await?;
        scope.commit().await?;
        Ok(Json(
            json!({ "values": serialized.pop().unwrap_or_else(|| json!({})) }),
        ))
    }

    pub(crate) async fn unlink(
        State(state): State<ServerState>,
        Path(model): Path<String>,
        headers: HeaderMap,
        Json(request): Json<IdsRequest>,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let records = scope.environment.browse(&model, request.ids.clone());
        records.unlink(&mut scope.environment).await?;
        AuditRecorder::record(
            &mut scope.environment,
            &model,
            &request.ids,
            "unlink",
            None,
            JsonValue::Null,
        )
        .await?;
        scope.commit().await?;
        Ok(Json(json!({ "ok": true })))
    }

    /// Reads records to export: the user needs `export` on every record
    /// besides `read`; hidden fields are left out.
    pub(crate) async fn export(
        State(state): State<ServerState>,
        Path(model): Path<String>,
        headers: HeaderMap,
        Json(request): Json<ExportRequest>,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let registry = state.registry.current();
        let schema = registry.model(&model)?;
        scope
            .environment
            .ensure_operation(&model, Operation::EXPORT, &request.ids)
            .await?;
        let fields: Vec<&str> = request.fields.iter().map(String::as_str).collect();
        let records = scope
            .environment
            .browse(&model, request.ids.clone())
            .read(&mut scope.environment, &fields)
            .await?;
        let records = RecordSerializer::serialize(&mut scope.environment, schema, &records).await?;
        AuditRecorder::record(
            &mut scope.environment,
            &model,
            &request.ids,
            "call",
            Some(Operation::EXPORT),
            json!({ "fields": request.fields }),
        )
        .await?;
        scope.commit().await?;
        Ok(Json(json!({ "records": records })))
    }

    /// Creates records from imported rows: the user needs `import` and `create`.
    pub(crate) async fn import(
        State(state): State<ServerState>,
        Path(model): Path<String>,
        headers: HeaderMap,
        Json(request): Json<ImportRequest>,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let registry = state.registry.current();
        let schema = registry.model(&model)?;
        scope.ensure(&model, Operation::IMPORT).await?;
        let rows = request
            .rows
            .iter()
            .map(|row| ValuesReader::read(schema, row))
            .collect::<Result<Vec<_>, _>>()?;
        let created = scope
            .environment
            .create(&model, rows)
            .await
            .map_err(|error| {
                ApiError::from(error).localized(&state.translations, &scope.user.language)
            })?;
        AuditRecorder::record(
            &mut scope.environment,
            &model,
            created.ids(),
            "create",
            Some(Operation::IMPORT),
            JsonValue::Array(request.rows.into_iter().map(JsonValue::Object).collect()),
        )
        .await?;
        scope.commit().await?;
        Ok(Json(json!({ "ids": created.ids() })))
    }

    pub(crate) async fn name_search(
        State(state): State<ServerState>,
        Path(model): Path<String>,
        headers: HeaderMap,
        Json(request): Json<NameSearchRequest>,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let limit = request
            .limit
            .unwrap_or(NameSearchRequest::DEFAULT_LIMIT)
            .min(NameSearchRequest::DEFAULT_LIMIT * 10);
        request.context.apply(&mut scope.environment);
        let found = scope
            .environment
            .name_search(&model, &request.query, limit)
            .await?;
        let results: Vec<JsonValue> = found
            .into_iter()
            .map(|(id, name)| json!([id, name]))
            .collect();
        scope.commit().await?;
        Ok(Json(json!({ "results": results })))
    }

    pub(crate) async fn call(
        State(state): State<ServerState>,
        Path((model, method)): Path<(String, String)>,
        headers: HeaderMap,
        Json(request): Json<CallRequest>,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let registry = state.registry.current();
        let chain = registry.method(&model, &method)?;
        if chain.exposure == MethodExposure::Private {
            return Err(ApiError::not_found(format!(
                "`{model}.{method}` is not exposed"
            )));
        }
        let changes = chain.exposure == MethodExposure::Write;
        if changes && scope.simulating {
            return Err(ApiError::new(
                StatusCode::FORBIDDEN,
                ApiError::ACCESS_DENIED,
                "Actions that change data do not run while seeing the application as another user",
            ));
        }
        let records = scope.environment.browse(&model, request.ids.clone());
        let result = records
            .call(&mut scope.environment, &method, request.arguments.clone())
            .await
            .map_err(|error| {
                ApiError::from(error).localized(&state.translations, &scope.user.language)
            })?;
        if changes {
            AuditRecorder::record(
                &mut scope.environment,
                &model,
                &request.ids,
                "call",
                Some(&method),
                request.arguments,
            )
            .await?;
        }
        let simulating = scope.simulating;
        scope.commit().await?;
        if changes && !simulating {
            ModuleOperations::apply_pending(&state).await?;
        }
        Ok(Json(json!({ "result": result })))
    }
}
