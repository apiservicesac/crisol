use axum::Json;
use axum::extract::{Path, State};
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{ModelSchema, Operation};
use crisol_security::{Grant, GrantLoader, PermissionExplainer, UserContextLoader};
use serde_json::{Value as JsonValue, json};
use sqlx::Row;

use crate::request_scope::RequestScope;
use crate::requests::{ExplainRequest, SimulateRequest};
use crate::{ApiError, ApiResult, ServerState};
use crisol_orm::sql::TableAlias;

pub(crate) struct PermissionEndpoints;

impl PermissionEndpoints {
    pub(crate) async fn operations(
        State(state): State<ServerState>,
        scope: RequestScope,
        Path(model): Path<String>,
    ) -> ApiResult {
        let registry = state.registry.current();
        registry.model(&model)?;
        let mut operations: Vec<JsonValue> = Operation::STANDARD
            .iter()
            .map(|operation| json!({ "name": operation, "method": false, "description": false }))
            .collect();
        let mut named: Vec<JsonValue> = registry
            .methods_of(&model)
            .filter_map(|chain| {
                let operation = chain.permission.as_ref()?.operation();
                Some(json!({ "name": operation, "method": chain.method, "description": chain.description }))
            })
            .collect();
        named.sort_by(|left, right| left["name"].as_str().cmp(&right["name"].as_str()));
        operations.extend(named);
        scope.commit().await?;
        Ok(Json(JsonValue::Array(operations)))
    }

    pub(crate) async fn explain(
        State(state): State<ServerState>,
        mut scope: RequestScope,
        Json(request): Json<ExplainRequest>,
    ) -> ApiResult {
        scope.ensure(Grant::NAME, &Operation::Read).await?;
        state.registry.current().model(&request.model)?;
        let operation = Operation::parse(&request.operation).ok_or_else(|| {
            ApiError::bad_request(format!("invalid operation `{}`", request.operation))
        })?;
        let explanation = PermissionExplainer::explain(
            &mut scope.environment,
            &state.permissions,
            request.user_id,
            &request.model,
            &operation,
            request.record_id,
        )
        .await?;
        scope.commit().await?;
        Ok(Json(
            serde_json::to_value(explanation)
                .map_err(|error| ApiError::internal(error.to_string()))?,
        ))
    }

    pub(crate) async fn simulate(
        State(state): State<ServerState>,
        mut scope: RequestScope,
        Json(request): Json<SimulateRequest>,
    ) -> ApiResult {
        scope.ensure(Grant::NAME, &Operation::Read).await?;
        let environment = &mut scope.environment;
        let user = environment
            .as_superuser(async |environment| {
                UserContextLoader::load(environment, request.user_id).await
            })
            .await;
        let policy = state.permissions.policy(environment, &user?).await?;
        let registry = state.registry.current();
        let mut models: Vec<String> = if request.models.is_empty() {
            registry
                .models()
                .map(|schema| schema.name().to_owned())
                .collect()
        } else {
            request.models.clone()
        };
        models.sort();
        let mut summary = Vec::with_capacity(models.len());
        for model in models {
            registry.model(&model)?;
            let mut allowed = Vec::new();
            let mut limited = Vec::new();
            for operation in registry.operations_of(&model) {
                let rule = policy.rule_at(environment, &model, &operation, 0).await?;
                if rule.allowed {
                    if rule.record_predicate().is_some() {
                        limited.push(operation.clone());
                    }
                    allowed.push(operation);
                }
            }
            if allowed.is_empty() {
                continue;
            }
            let permissions = policy.model_permissions(environment, &model).await?;
            let fields: Vec<JsonValue> = permissions
                .field_access
                .restricted()
                .into_iter()
                .map(|(field, level)| json!([field, level.code()]))
                .collect();
            summary.push(json!({ "model": model, "operations": allowed, "limited": limited, "fields": fields }));
        }
        scope.commit().await?;
        Ok(Json(
            json!({ "user_id": request.user_id, "models": summary }),
        ))
    }

    pub(crate) async fn review(
        State(state): State<ServerState>,
        mut scope: RequestScope,
        Path(grant_id): Path<i64>,
    ) -> ApiResult {
        scope.ensure(Grant::NAME, &Operation::Read).await?;
        let environment = &mut scope.environment;
        let grant = environment
            .as_superuser(async |environment| {
                GrantLoader::active_by_id(environment, grant_id).await
            })
            .await;
        let grant = grant?
            .ok_or_else(|| ApiError::not_found(format!("no active permission {grant_id}")))?;
        let registry = state.registry.current();
        let schema = registry.model(&grant.model)?;
        let operation = grant
            .operations
            .listed()
            .first()
            .cloned()
            .unwrap_or(Operation::Read);
        let fragment = scope
            .policy
            .grant_records(&mut scope.environment, &grant.model, &operation, &grant)
            .await?;
        let mut parameters = SqlParameters::new();
        let condition = parameters.append(&fragment, TableAlias::RULE_TARGET);
        let sql = format!(
            "EXPLAIN (FORMAT JSON) SELECT {} FROM {} {alias} WHERE COALESCE(({condition}), FALSE)",
            SqlIdentifier::qualified(TableAlias::RULE_TARGET, ModelSchema::ID)?,
            SqlIdentifier::quote(schema.table())?,
            alias = TableAlias::RULE_TARGET
        );
        let rows = scope
            .environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let plan: JsonValue = rows
            .first()
            .map(|row| row.try_get::<JsonValue, _>(0))
            .transpose()?
            .unwrap_or(JsonValue::Null);
        let mut scans = Vec::new();
        Self::scans(&plan, &mut scans);
        let full_scan = scans
            .iter()
            .any(|(node, relation)| node == "Seq Scan" && relation == schema.table());
        let total_cost = plan[0]["Plan"]["Total Cost"].as_f64().unwrap_or_default();
        scope.commit().await?;
        Ok(Json(json!({
            "grant_id": grant_id,
            "condition": fragment.sql(),
            "uses_index": !full_scan,
            "total_cost": total_cost,
            "scans": scans.iter().map(|(node, relation)| json!([node, relation])).collect::<Vec<_>>(),
        })))
    }

    fn scans(node: &JsonValue, found: &mut Vec<(String, String)>) {
        match node {
            JsonValue::Array(items) => items.iter().for_each(|item| Self::scans(item, found)),
            JsonValue::Object(object) => {
                if let (Some(JsonValue::String(kind)), Some(JsonValue::String(relation))) =
                    (object.get("Node Type"), object.get("Relation Name"))
                {
                    found.push((kind.clone(), relation.clone()));
                }
                object.values().for_each(|value| Self::scans(value, found));
            }
            _ => {}
        }
    }
}
