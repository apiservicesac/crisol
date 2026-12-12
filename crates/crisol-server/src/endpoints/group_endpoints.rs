use std::collections::HashMap;

use axum::Json;
use axum::extract::{Path, State};
use crisol_core::{DateGranularity, DomainParser, FieldKind, GroupBy, Value};
use serde_json::{Map, Value as JsonValue, json};

use crate::request_scope::RequestScope;
use crate::requests::ReadGroupRequest;
use crate::responses::{DisplayNames, GroupTotals, ValueLabeler};
use crate::{ApiResult, ServerState};

pub(crate) struct GroupEndpoints;

impl GroupEndpoints {
    pub(crate) async fn read_group(
        State(state): State<ServerState>,
        mut scope: RequestScope,
        Path(model): Path<String>,
        Json(request): Json<ReadGroupRequest>,
    ) -> ApiResult {
        let registry = state.registry.current();
        let schema = registry.model(&model)?;
        let group_by = GroupBy::parse(&request.groupby)?;
        let field = schema.field(&group_by.field_name)?;
        let granularity = group_by.granularity_for(&field.kind)?;
        let domain = DomainParser::parse(&request.domain)?;
        request.context.apply(&mut scope.environment);
        let aggregates: Vec<&str> = request.aggregates.iter().map(String::as_str).collect();
        let groups = scope
            .environment
            .read_group(&model, &domain, &group_by, &aggregates)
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
        let totals = GroupTotals::of(&groups)?;
        let mut rendered = Vec::with_capacity(groups.len());
        for group in &groups {
            let value = match (&field.kind, &group.value) {
                (FieldKind::Many2one { .. }, Value::Integer(id)) => {
                    json!([id, labeler.label(field, &group.value)])
                }
                (_, other) => other.to_json(),
            };
            let label = match (&group.value, granularity) {
                (Value::Text(bucket), Some(_)) => bucket.clone(),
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
                "domain": Self::group_domain(&field.name, &group.value, granularity),
            }));
        }
        scope.commit().await?;
        Ok(Json(
            json!({ "groups": rendered, "totals": totals.to_json() }),
        ))
    }

    fn group_domain(
        field_name: &str,
        value: &Value,
        granularity: Option<DateGranularity>,
    ) -> JsonValue {
        match (value, granularity) {
            (Value::Null, _) => json!([[field_name, "=", false]]),
            (Value::Text(bucket), Some(granularity)) => match granularity.range(bucket) {
                Some((start, end)) => {
                    json!([
                        [field_name, ">=", start.to_string()],
                        [field_name, "<", end.to_string()]
                    ])
                }
                None => json!([[field_name, "=", bucket]]),
            },
            (other, _) => json!([[field_name, "=", other.to_json()]]),
        }
    }
}
