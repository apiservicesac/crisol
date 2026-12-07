use std::collections::HashMap;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use chrono::{Months, NaiveDate};
use crisol_core::{DomainParser, FieldKind, ServerDateFormat, Value};
use serde_json::{Map, Value as JsonValue, json};

use crate::request_scope::RequestScope;
use crate::requests::ReadGroupRequest;
use crate::responses::{DisplayNames, ValueLabeler};
use crate::{ApiError, ServerState};

/// `read_group`: one group per value of a field, with counts, sums and the
/// domain that opens each group's records.
pub(crate) struct GroupEndpoints;

impl GroupEndpoints {
    pub(crate) async fn read_group(
        State(state): State<ServerState>,
        Path(model): Path<String>,
        headers: HeaderMap,
        Json(request): Json<ReadGroupRequest>,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let registry = state.registry.current();
        let schema = registry.model(&model)?;
        let (field_name, granularity) = request
            .groupby
            .split_once(':')
            .unwrap_or((request.groupby.as_str(), ""));
        let field = schema.field(field_name)?;
        let domain = DomainParser::parse(&request.domain)?;
        request.context.apply(&mut scope.environment);
        let aggregates: Vec<&str> = request.aggregates.iter().map(String::as_str).collect();
        let groups = scope
            .environment
            .read_group(&model, &domain, &request.groupby, &aggregates)
            .await?;
        let names = match &field.kind {
            FieldKind::Many2one { comodel, .. } => {
                let ids: Vec<i64> = groups
                    .iter()
                    .filter_map(|group| group.value.as_integer())
                    .collect();
                DisplayNames::resolve(&mut scope.environment, comodel, &ids).await?
            }
            _ => HashMap::new(),
        };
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
        let mut totals = Map::new();
        let mut total_count = 0;
        let mut rendered = Vec::with_capacity(groups.len());
        for group in &groups {
            total_count += group.count;
            for (name, sum) in &group.sums {
                let accumulated = totals
                    .get(name)
                    .and_then(JsonValue::as_f64)
                    .unwrap_or_default();
                let addend = sum
                    .to_json()
                    .as_str()
                    .and_then(|text| text.parse::<f64>().ok())
                    .or_else(|| sum.to_json().as_f64())
                    .unwrap_or_default();
                totals.insert(name.clone(), json!(accumulated + addend));
            }
            let value = match (&field.kind, &group.value) {
                (FieldKind::Many2one { .. }, Value::Integer(id)) => {
                    json!([id, labeler.label(field, &group.value)])
                }
                (_, other) => other.to_json(),
            };
            let label = match (&group.value, granularity.is_empty()) {
                (Value::Text(bucket), false) => bucket.clone(),
                _ => labeler.label(field, &group.value),
            };
            let sums: Map<String, JsonValue> = group
                .sums
                .iter()
                .map(|(name, sum)| (name.clone(), sum.to_json()))
                .collect();
            rendered.push(json!({
                "value": value,
                "label": label,
                "count": group.count,
                "aggregates": sums,
                "domain": Self::group_domain(field_name, &field.kind, &group.value, granularity),
            }));
        }
        scope.commit().await?;
        Ok(Json(
            json!({ "groups": rendered, "totals": { "count": total_count, "aggregates": totals } }),
        ))
    }

    fn group_domain(
        field_name: &str,
        kind: &FieldKind,
        value: &Value,
        granularity: &str,
    ) -> JsonValue {
        match (kind, value) {
            (_, Value::Null) => json!([[field_name, "=", false]]),
            (FieldKind::Date | FieldKind::DateTime, Value::Text(bucket)) => {
                match Self::bucket_range(bucket, granularity) {
                    Some((start, end)) => {
                        json!([[field_name, ">=", start], [field_name, "<", end]])
                    }
                    None => json!([[field_name, "=", bucket]]),
                }
            }
            (_, other) => json!([[field_name, "=", other.to_json()]]),
        }
    }

    /// `2026-12` (month) becomes `["2026-12-01", "2027-01-01"]`.
    fn bucket_range(bucket: &str, granularity: &str) -> Option<(String, String)> {
        let (start, months) = match granularity {
            "year" => (
                NaiveDate::parse_from_str(&format!("{bucket}-01-01"), ServerDateFormat::DATE)
                    .ok()?,
                12,
            ),
            "day" => {
                let day = NaiveDate::parse_from_str(bucket, ServerDateFormat::DATE).ok()?;
                return Some((day.to_string(), day.succ_opt()?.to_string()));
            }
            _ => (
                NaiveDate::parse_from_str(&format!("{bucket}-01"), ServerDateFormat::DATE).ok()?,
                1,
            ),
        };
        Some((
            start.to_string(),
            start.checked_add_months(Months::new(months))?.to_string(),
        ))
    }
}
