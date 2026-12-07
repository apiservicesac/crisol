use std::collections::BTreeMap;

use crisol_core::{DomainParser, Value};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::{Value as Json, json};

use super::{ActivityStates, DocumentNames};

/// The user's open activities grouped by model, with how many are
/// overdue, due today and planned (Odoo's `res.users._get_activity_groups`
/// of the systray's activity menu), and each activity for the My
/// Activities page.
pub struct ActivityGroups;

impl ActivityGroups {
    pub const MODEL: &'static str = "mail.activity";

    pub async fn of(environment: &mut Environment) -> Result<Json, OrmError> {
        let Some(user_id) = environment.user_id() else {
            return Ok(json!([]));
        };
        let domain = DomainParser::parse(&json!([["user_id", "=", user_id]]))?;
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        Self::MODEL,
                        &domain,
                        &[
                            "id",
                            "res_model",
                            "res_id",
                            "res_name",
                            "summary",
                            "activity_type_id",
                            "icon",
                            "date_deadline",
                        ],
                        &SearchOptions::new().order("date_deadline, id"),
                    )
                    .await
            })
            .await;
        let rows = rows?;
        let today = ActivityStates::today(environment).await?;
        let type_ids: Vec<i64> = rows
            .iter()
            .filter_map(|row| row.get("activity_type_id").and_then(Value::as_integer))
            .collect();
        let types = environment
            .display_names("mail.activity.type", &type_ids)
            .await?;
        let mut groups: BTreeMap<String, (Json, Vec<Json>)> = BTreeMap::new();
        for row in &rows {
            let Some(model) = row.get("res_model").and_then(Value::as_text) else {
                continue;
            };
            let state = match row.get("date_deadline") {
                Some(Value::Date(deadline)) => ActivityStates::state_of(*deadline, today),
                _ => ActivityStates::PLANNED,
            };
            if !groups.contains_key(model) {
                let label = DocumentNames::model_label(environment, model).await?;
                groups.insert(
                    model.to_owned(),
                    (json!({"model": model, "name": label, "overdue": 0, "today": 0, "planned": 0}), Vec::new()),
                );
            }
            let Some((counts, activities)) = groups.get_mut(model) else {
                continue;
            };
            counts[state] = json!(counts[state].as_i64().unwrap_or_default() + 1);
            let activity_type = row
                .get("activity_type_id")
                .and_then(Value::as_integer)
                .map_or(Json::Bool(false), |type_id| {
                    json!([type_id, types.get(&type_id).cloned().unwrap_or_default()])
                });
            activities.push(json!({
                "id": row.get("id").map(Value::to_json),
                "res_id": row.get("res_id").map(Value::to_json),
                "res_name": row.get("res_name").map_or(Json::Bool(false), Value::to_json),
                "summary": row.get("summary").map_or(Json::Bool(false), Value::to_json),
                "activity_type": activity_type,
                "icon": row.get("icon").map_or(Json::Bool(false), Value::to_json),
                "date_deadline": row.get("date_deadline").map(Value::to_json),
                "state": state,
            }));
        }
        Ok(Json::Array(
            groups
                .into_values()
                .map(|(mut counts, activities)| {
                    counts["total"] = json!(activities.len());
                    counts["activities"] = Json::Array(activities);
                    counts
                })
                .collect(),
        ))
    }
}
