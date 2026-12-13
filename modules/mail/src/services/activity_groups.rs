use std::collections::{BTreeMap, HashMap};

use crisol_core::{Domain, FieldValues, Order, Value};
use crisol_orm::{Environment, ModelSchema, OrmError, SearchOptions};
use serde_json::{Value as Json, json};

use super::{ActivityStates, DocumentNames};
use crate::models::{Activity, ActivityType};

pub struct ActivityGroups;

impl ActivityGroups {
    pub const FIELDS: [&'static str; 8] = [
        ModelSchema::ID,
        Activity::FIELD_RES_MODEL,
        Activity::FIELD_RES_ID,
        Activity::FIELD_RES_NAME,
        Activity::FIELD_SUMMARY,
        Activity::FIELD_ACTIVITY_TYPE_ID,
        Activity::FIELD_ICON,
        Activity::FIELD_DATE_DEADLINE,
    ];

    pub async fn of(environment: &mut Environment) -> Result<Json, OrmError> {
        let Some(user_id) = environment.context().user_id() else {
            return Ok(json!([]));
        };
        let rows = Self::activities(environment, user_id).await?;
        let today = ActivityStates::today(environment).await?;
        let type_ids: Vec<i64> = rows
            .iter()
            .filter_map(|row| {
                row.get(Activity::FIELD_ACTIVITY_TYPE_ID)
                    .and_then(Value::as_integer)
            })
            .collect();
        let types = environment
            .display_names(ActivityType::NAME, &type_ids)
            .await?;
        let mut groups: BTreeMap<String, (Json, Vec<Json>)> = BTreeMap::new();
        for row in &rows {
            let Some(model) = row.get(Activity::FIELD_RES_MODEL).and_then(Value::as_text) else {
                continue;
            };
            let state = match row.get(Activity::FIELD_DATE_DEADLINE) {
                Some(Value::Date(deadline)) => ActivityStates::state_of(*deadline, today),
                _ => ActivityStates::PLANNED,
            };
            if !groups.contains_key(model) {
                let label = DocumentNames::model_label(environment, model).await?;
                let counts =
                    json!({"model": model, "name": label, "overdue": 0, "today": 0, "planned": 0});
                groups.insert(model.to_owned(), (counts, Vec::new()));
            }
            let Some((counts, activities)) = groups.get_mut(model) else {
                continue;
            };
            counts[state] = json!(counts[state].as_i64().unwrap_or_default() + 1);
            activities.push(Self::activity(row, state, &types));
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

    async fn activities(
        environment: &mut Environment,
        user_id: i64,
    ) -> Result<Vec<FieldValues>, OrmError> {
        let domain = Domain::equal(Activity::FIELD_USER_ID, json!(user_id));
        let order = Order::by(Activity::FIELD_DATE_DEADLINE).then_by(ModelSchema::ID);
        environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        Activity::NAME,
                        &domain,
                        &Self::FIELDS,
                        &SearchOptions::new().order(order),
                    )
                    .await
            })
            .await
    }

    fn activity(row: &FieldValues, state: &str, types: &HashMap<i64, String>) -> Json {
        let optional = |field: &str| row.get(field).map_or(Json::Bool(false), Value::to_json);
        let activity_type = row
            .get(Activity::FIELD_ACTIVITY_TYPE_ID)
            .and_then(Value::as_integer)
            .map_or(Json::Bool(false), |type_id| {
                json!([type_id, types.get(&type_id).cloned().unwrap_or_default()])
            });
        json!({
            "id": row.get(ModelSchema::ID).map(Value::to_json),
            "res_id": row.get(Activity::FIELD_RES_ID).map(Value::to_json),
            "res_name": optional(Activity::FIELD_RES_NAME),
            "summary": optional(Activity::FIELD_SUMMARY),
            "activity_type": activity_type,
            "icon": optional(Activity::FIELD_ICON),
            "date_deadline": row.get(Activity::FIELD_DATE_DEADLINE).map(Value::to_json),
            "state": state,
        })
    }
}
