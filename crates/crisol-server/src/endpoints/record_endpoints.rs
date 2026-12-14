use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use crisol_core::{DomainParser, Order};
use crisol_orm::{MethodExposure, Operation, SearchOptions};
use serde_json::{Value as JsonValue, json};

use crate::request_scope::RequestScope;
use crate::requests::ValuesReader;
use crate::requests::{
    CallRequest, CopyRequest, CreateRequest, ExportRequest, IdsRequest, ImportRequest,
    NameSearchRequest, OnchangeRequest, ReadRequest, SearchReadRequest, WriteRequest,
};
use crate::responses::RecordSerializer;
use crate::{ApiError, ApiResult, FieldLabelCache, ModuleOperations, ServerState};

pub(crate) struct RecordEndpoints;

impl RecordEndpoints {
    pub(crate) async fn search_read(
        State(state): State<ServerState>,
        mut scope: RequestScope,
        Path(model): Path<String>,
        Json(request): Json<SearchReadRequest>,
    ) -> ApiResult {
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
            options = options.order(Order::parse(order)?);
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
                    .search_count(
                        &model,
                        &domain,
                        &SearchOptions::new().count_limit(count_limit.max(0) + 1),
                    )
                    .await?;
                (counted.min(count_limit), counted > count_limit)
            }
            None => (
                scope
                    .environment
                    .search_count(&model, &domain, &SearchOptions::new())
                    .await?,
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
        mut scope: RequestScope,
        Path(model): Path<String>,
        Json(request): Json<ReadRequest>,
    ) -> ApiResult {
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
        mut scope: RequestScope,
        Path(model): Path<String>,
        Json(request): Json<CreateRequest>,
    ) -> ApiResult {
        let registry = state.registry.current();
        let schema = registry.model(&model)?;
        let values = ValuesReader::read(schema, &request.values)?;
        let created = scope.environment.create(&model, vec![values]).await?;
        let id = created.ids()[0];
        if request.fields.is_empty() {
            scope.commit().await?;
            return Ok(Json(json!({ "id": id })));
        }
        let fields: Vec<&str> = request.fields.iter().map(String::as_str).collect();
        let records = created.read(&mut scope.environment, &fields).await?;
        let records = RecordSerializer::serialize(&mut scope.environment, schema, &records).await?;
        scope.commit().await?;
        Ok(Json(
            json!({ "id": id, "record": records.into_iter().next() }),
        ))
    }

    pub(crate) async fn copy(
        State(state): State<ServerState>,
        mut scope: RequestScope,
        Path(model): Path<String>,
        Json(request): Json<CopyRequest>,
    ) -> ApiResult {
        let registry = state.registry.current();
        let default = ValuesReader::read(registry.model(&model)?, &request.default)?;
        let records = scope.environment.browse(&model, request.ids);
        let copies = records.copy(&mut scope.environment, &default).await?;
        scope.commit().await?;
        Ok(Json(json!({ "ids": copies.ids() })))
    }

    pub(crate) async fn write(
        State(state): State<ServerState>,
        mut scope: RequestScope,
        Path(model): Path<String>,
        Json(request): Json<WriteRequest>,
    ) -> ApiResult {
        let registry = state.registry.current();
        let values = ValuesReader::read(registry.model(&model)?, &request.values)?;
        let records = scope.environment.browse(&model, request.ids);
        records.write(&mut scope.environment, values).await?;
        scope.commit().await?;
        if FieldLabelCache::SOURCE_MODELS.contains(&model.as_str()) {
            state.field_labels.clear();
        }
        Ok(Json(json!({ "ok": true })))
    }

    pub(crate) async fn onchange(
        State(state): State<ServerState>,
        mut scope: RequestScope,
        Path(model): Path<String>,
        Json(request): Json<OnchangeRequest>,
    ) -> ApiResult {
        let registry = state.registry.current();
        let schema = registry.model(&model)?;
        let values = ValuesReader::read_form(schema, &request.values)?;
        let changed = scope
            .environment
            .onchange(&model, values, request.field.as_deref())
            .await?;
        let mut serialized =
            RecordSerializer::serialize(&mut scope.environment, schema, &[changed]).await?;
        scope.commit().await?;
        Ok(Json(
            json!({ "values": serialized.pop().unwrap_or_else(|| json!({})) }),
        ))
    }

    pub(crate) async fn unlink(
        mut scope: RequestScope,
        Path(model): Path<String>,
        Json(request): Json<IdsRequest>,
    ) -> ApiResult {
        let records = scope.environment.browse(&model, request.ids);
        records.unlink(&mut scope.environment).await?;
        scope.commit().await?;
        Ok(Json(json!({ "ok": true })))
    }

    pub(crate) async fn export(
        State(state): State<ServerState>,
        mut scope: RequestScope,
        Path(model): Path<String>,
        Json(request): Json<ExportRequest>,
    ) -> ApiResult {
        let registry = state.registry.current();
        let schema = registry.model(&model)?;
        let fields: Vec<&str> = request.fields.iter().map(String::as_str).collect();
        let records = scope
            .environment
            .browse(&model, request.ids)
            .export(&mut scope.environment, &fields)
            .await?;
        let records = RecordSerializer::serialize(&mut scope.environment, schema, &records).await?;
        scope.commit().await?;
        Ok(Json(json!({ "records": records })))
    }

    pub(crate) async fn import(
        State(state): State<ServerState>,
        mut scope: RequestScope,
        Path(model): Path<String>,
        Json(request): Json<ImportRequest>,
    ) -> ApiResult {
        let registry = state.registry.current();
        let schema = registry.model(&model)?;
        scope.ensure(&model, &Operation::Import).await?;
        let rows = request
            .rows
            .iter()
            .map(|row| ValuesReader::read(schema, row))
            .collect::<Result<Vec<_>, _>>()?;
        let created = scope.environment.create(&model, rows).await?;
        scope.commit().await?;
        Ok(Json(json!({ "ids": created.ids() })))
    }

    pub(crate) async fn name_search(
        mut scope: RequestScope,
        Path(model): Path<String>,
        Json(request): Json<NameSearchRequest>,
    ) -> ApiResult {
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
        mut scope: RequestScope,
        Path((model, method)): Path<(String, String)>,
        Json(request): Json<CallRequest>,
    ) -> ApiResult {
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
        let records = scope.environment.browse(&model, request.ids);
        let result = records
            .call(&mut scope.environment, &method, request.arguments)
            .await?;

        let apply_modules = changes && !scope.simulating && scope.environment.modules_marked();
        scope.commit().await?;
        if apply_modules {
            ModuleOperations::apply_pending(&state).await?;
        }
        Ok(Json(json!({ "result": result })))
    }
}
