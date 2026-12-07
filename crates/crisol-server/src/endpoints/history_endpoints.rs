use std::collections::HashMap;

use axum::Json;
use axum::extract::{Path, State};
use chrono::{DateTime, Utc};
use crisol_core::{FieldKind, Value};
use crisol_orm::Operation;
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use serde_json::{Value as JsonValue, json};
use sqlx::Row;

use crate::request_scope::RequestScope;
use crate::requests::HistoryRequest;
use crate::responses::{DisplayNames, ValueLabeler};
use crate::{ApiResult, ServerState};

/// The audit trail of one record, newest first, with readable old → new values.
pub(crate) struct HistoryEndpoints;

impl HistoryEndpoints {
    pub(crate) const LIMIT: i64 = 200;
    /// The table of `audit.log`, which base declares.
    pub(crate) const AUDIT_TABLE: &'static str = "audit_log";
    pub(crate) const USER_MODEL: &'static str = "res.users";

    pub(crate) async fn history(
        State(state): State<ServerState>,
        mut scope: RequestScope,
        Path(model): Path<String>,
        Json(request): Json<HistoryRequest>,
    ) -> ApiResult {
        scope
            .environment
            .ensure_operation(&model, Operation::READ, &[request.id])
            .await?;
        let field_access = scope.environment.field_access(&model).await?;
        let registry = state.registry.current();
        let schema = registry.model(&model)?;
        let mut parameters = SqlParameters::new();
        let model_parameter =
            parameters.push_value(&FieldKind::Char, &Value::from(model.as_str()))?;
        let record_parameter =
            parameters.push_value(&FieldKind::Json, &Value::Json(json!([request.id])))?;
        let audit_table = SqlIdentifier::quote(Self::AUDIT_TABLE)?;
        let sql = format!(
            "SELECT id, create_date, user_id, operation, method, changes FROM {audit_table} \
             WHERE model = {model_parameter} AND record_ids @> {record_parameter} \
             ORDER BY id DESC LIMIT {}",
            Self::LIMIT
        );
        let rows = scope
            .environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let mut entries = Vec::with_capacity(rows.len());
        let mut user_ids = Vec::new();
        let mut related: HashMap<String, Vec<i64>> = HashMap::new();
        let mut decoded = Vec::with_capacity(rows.len());
        for row in &rows {
            let changes: Option<JsonValue> = row.try_get(5)?;
            let user_id: Option<i64> = row.try_get(2)?;
            user_ids.extend(user_id);
            let mut tracked = Vec::new();
            if let Some(JsonValue::Object(fields)) = &changes {
                for (field_name, change) in fields {
                    let (Ok(field), Some(old), Some(new)) = (
                        schema.field(field_name),
                        change.get("old"),
                        change.get("new"),
                    ) else {
                        continue;
                    };
                    if field_access
                        .as_ref()
                        .is_some_and(|access| access.is_hidden(field_name))
                    {
                        continue;
                    }
                    let old = Value::from_json(&field.kind, old).unwrap_or(Value::Null);
                    let new = Value::from_json(&field.kind, new).unwrap_or(Value::Null);
                    if let FieldKind::Many2one { comodel, .. } = &field.kind {
                        related
                            .entry(comodel.clone())
                            .or_default()
                            .extend(old.as_integer().into_iter().chain(new.as_integer()));
                    }
                    tracked.push((field, old, new));
                }
            }
            decoded.push((row, user_id, tracked));
        }
        let users =
            DisplayNames::resolve(&mut scope.environment, Self::USER_MODEL, &user_ids).await?;
        let mut names: HashMap<i64, String> = HashMap::new();
        for (comodel, ids) in &related {
            names.extend(DisplayNames::resolve(&mut scope.environment, comodel, ids).await?);
        }
        let labels = state
            .field_labels
            .labels(&mut scope.environment, schema)
            .await?;
        let labeler = ValueLabeler {
            translations: &state.translations,
            language: &scope.user.language,
            labels: &labels,
            names: &names,
        };
        for (row, user_id, tracked) in decoded {
            let date: DateTime<Utc> = row.try_get(1)?;
            let method: Option<String> = row.try_get(4)?;
            let changes: Vec<JsonValue> = tracked
                .iter()
                .map(|(field, old, new)| {
                    json!({
                        "field": field.name,
                        "label": labels.string(field),
                        "old": if old.is_null() { JsonValue::Bool(false) } else { JsonValue::String(labeler.label(field, old)) },
                        "new": if new.is_null() { JsonValue::Bool(false) } else { JsonValue::String(labeler.label(field, new)) },
                    })
                })
                .collect();
            entries.push(json!({
                "id": row.try_get::<i64, _>(0)?,
                "date": date.to_rfc3339(),
                "user": user_id.map_or(JsonValue::Bool(false), |id| json!([id, users.get(&id).cloned().unwrap_or_default()])),
                "operation": row.try_get::<String, _>(3)?,
                "method": method.map_or(JsonValue::Bool(false), JsonValue::String),
                "changes": changes,
            }));
        }
        scope.commit().await?;
        Ok(Json(json!({ "entries": entries })))
    }
}
