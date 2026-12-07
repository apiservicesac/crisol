use axum::Json;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use crisol_core::{Domain, FieldValues, Value};
use crisol_orm::sql::{SqlFragment, SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Operation, SearchOptions};
use crisol_security::{GrantLoader, PermissionExplainer, UserContextLoader};
use serde_json::{Value as JsonValue, json};
use sqlx::Row;

use crate::request_scope::RequestScope;
use crate::requests::{ExplainRequest, SimulateRequest};
use crate::{ApiError, ServerState};

/// The permission screens' endpoints: operations of a model, explain,
/// simulate a user, review a grant's SQL, and the privileges of the user form.
pub(crate) struct PermissionEndpoints;

impl PermissionEndpoints {
    /// Who may look at other users' permissions: readers of `crisol.grant`.
    pub(crate) const GRANT_MODEL: &'static str = "crisol.grant";

    /// `GET /permissions/operations/{model}`: standard and named operations.
    pub(crate) async fn operations(
        State(state): State<ServerState>,
        Path(model): Path<String>,
        headers: HeaderMap,
    ) -> Result<Json<JsonValue>, ApiError> {
        let scope = RequestScope::open(&state, &headers).await?;
        let registry = state.registry.current();
        registry.model(&model)?;
        let mut operations: Vec<JsonValue> = Operation::STANDARD
            .iter()
            .map(|operation| json!({ "name": operation, "method": false, "description": false }))
            .collect();
        let mut named: Vec<JsonValue> = registry
            .methods_of(&model)
            .filter_map(|chain| {
                let permission = chain.permission.as_deref()?;
                let operation = Operation::from_permission(&model, permission)?;
                Some(json!({ "name": operation, "method": chain.method, "description": chain.description }))
            })
            .collect();
        named.sort_by(|left, right| left["name"].as_str().cmp(&right["name"].as_str()));
        operations.extend(named);
        scope.commit().await?;
        Ok(Json(JsonValue::Array(operations)))
    }

    /// `POST /permissions/explain`: why a user may or may not do something.
    pub(crate) async fn explain(
        State(state): State<ServerState>,
        headers: HeaderMap,
        Json(request): Json<ExplainRequest>,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        scope.ensure(Self::GRANT_MODEL, Operation::READ).await?;
        state.registry.current().model(&request.model)?;
        let explanation = PermissionExplainer::explain(
            &mut scope.environment,
            &state.permissions,
            request.user_id,
            &request.model,
            &request.operation,
            request.record_id,
        )
        .await?;
        scope.commit().await?;
        Ok(Json(
            serde_json::to_value(explanation)
                .map_err(|error| ApiError::internal(error.to_string()))?,
        ))
    }

    /// `POST /permissions/simulate`: what a user may do on each model.
    pub(crate) async fn simulate(
        State(state): State<ServerState>,
        headers: HeaderMap,
        Json(request): Json<SimulateRequest>,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        scope.ensure(Self::GRANT_MODEL, Operation::READ).await?;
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
                .map(|schema| schema.name.clone())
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
            let mut operations: Vec<String> = Operation::STANDARD
                .iter()
                .map(|operation| (*operation).to_owned())
                .collect();
            operations.extend(registry.methods_of(&model).filter_map(|chain| {
                Operation::from_permission(&model, chain.permission.as_deref()?).map(str::to_owned)
            }));
            for operation in operations {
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

    /// `GET /permissions/grants/{id}/review`: the SQL of a grant and whether
    /// PostgreSQL's plan for it reads the whole table.
    pub(crate) async fn review(
        State(state): State<ServerState>,
        Path(grant_id): Path<i64>,
        headers: HeaderMap,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        scope.ensure(Self::GRANT_MODEL, Operation::READ).await?;
        let environment = &mut scope.environment;
        let grants = environment
            .as_superuser(async |environment| GrantLoader::active(environment).await)
            .await;
        let grant = grants?
            .into_iter()
            .find(|grant| grant.id == grant_id)
            .ok_or_else(|| ApiError::not_found(format!("no active permission {grant_id}")))?;
        let registry = state.registry.current();
        let schema = registry.model(&grant.model)?;
        let operation = grant
            .operations
            .first()
            .cloned()
            .unwrap_or_else(|| Operation::READ.to_owned());
        let fragment = scope
            .policy
            .grant_records(&mut scope.environment, &grant.model, &operation, &grant)
            .await?;
        let mut parameters = SqlParameters::new();
        let condition = parameters.append(&fragment, SqlFragment::ALIAS);
        let sql = format!(
            "EXPLAIN (FORMAT JSON) SELECT {alias}.\"id\" FROM {} {alias} WHERE COALESCE(({condition}), FALSE)",
            SqlIdentifier::quote(&schema.table)?,
            alias = SqlFragment::ALIAS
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
            .any(|(node, relation)| node == "Seq Scan" && relation == &schema.table);
        let total_cost = plan[0]["Plan"]["Total Cost"].as_f64().unwrap_or_default();
        scope.commit().await?;
        Ok(Json(json!({
            "grant_id": grant_id,
            "condition": fragment.sql,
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

    /// `GET /permissions/privileges`: applications, their privileges and
    /// the groups each offers, lowest first, for the user form.
    pub(crate) async fn privileges(
        State(state): State<ServerState>,
        headers: HeaderMap,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let environment = &mut scope.environment;
        let loaded = environment
            .as_superuser(async |environment| Self::load_privileges(environment).await)
            .await;
        let body = loaded?;
        scope.commit().await?;
        Ok(Json(body))
    }

    async fn load_privileges(
        environment: &mut crisol_orm::Environment,
    ) -> Result<JsonValue, ApiError> {
        let options = SearchOptions::new();
        let categories = environment
            .search_read(
                "ir.module.category",
                &Domain::all(),
                &["name", "sequence"],
                &options,
            )
            .await?;
        let privileges = environment
            .search_read(
                "res.groups.privilege",
                &Domain::all(),
                &[
                    "name",
                    "description",
                    "placeholder",
                    "sequence",
                    "category_id",
                ],
                &options,
            )
            .await?;
        let groups = environment
            .search_read(
                "res.groups",
                &Domain::all(),
                &[
                    "name",
                    "comment",
                    "sequence",
                    "privilege_id",
                    "implied_ids",
                    "share",
                ],
                &SearchOptions::new().order("sequence, id"),
            )
            .await?;
        let id = |record: &FieldValues, field: &str| record.get(field).and_then(Value::as_integer);
        let text = |record: &FieldValues, field: &str| {
            record
                .get(field)
                .and_then(Value::as_text)
                .map_or(JsonValue::Bool(false), |text| json!(text))
        };
        let group_json = |group: &FieldValues| {
            json!({
                "id": id(group, "id"),
                "name": text(group, "name"),
                "comment": text(group, "comment"),
                "share": group.get("share") == Some(&Value::Boolean(true)),
                "implied_ids": match group.get("implied_ids") { Some(Value::Ids(ids)) => json!(ids), _ => json!([]) },
            })
        };
        let privilege_json = |privilege: &FieldValues| {
            let privilege_id = id(privilege, "id");
            json!({
                "id": privilege_id,
                "name": text(privilege, "name"),
                "description": text(privilege, "description"),
                "placeholder": text(privilege, "placeholder"),
                "groups": groups.iter().filter(|group| id(group, "privilege_id") == privilege_id).map(group_json).collect::<Vec<_>>(),
            })
        };
        let categories_json: Vec<JsonValue> = categories
            .iter()
            .map(|category| {
                let category_id = id(category, "id");
                json!({
                    "id": category_id,
                    "name": text(category, "name"),
                    "privileges": privileges.iter().filter(|privilege| id(privilege, "category_id") == category_id).map(privilege_json).collect::<Vec<_>>(),
                })
            })
            .filter(|category| category["privileges"].as_array().is_some_and(|items| !items.is_empty()))
            .collect();
        let others: Vec<JsonValue> = groups
            .iter()
            .filter(|group| id(group, "privilege_id").is_none())
            .map(group_json)
            .collect();
        Ok(json!({ "categories": categories_json, "other_groups": others }))
    }
}
