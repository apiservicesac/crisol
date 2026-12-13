use std::collections::HashMap;

use crisol_core::{FieldValues, Value};
use crisol_loader::ReflectedField;
use crisol_orm::{Environment, OrmError};
use serde_json::{Value as Json, json};

use super::ChatterValues;
use crate::models::TrackingValue;

pub struct ChatterTracking;

impl ChatterTracking {
    pub async fn of(
        environment: &mut Environment,
        rows: &[FieldValues],
    ) -> Result<HashMap<i64, Vec<Json>>, OrmError> {
        let ids: Vec<i64> = rows
            .iter()
            .flat_map(|row| ChatterValues::ids(row.get("tracking_value_ids")))
            .collect();
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        let values = environment
            .browse(TrackingValue::NAME, ids)
            .read(environment, &[])
            .await?;
        let field_ids = ChatterValues::linked_ids(&values, "field_id");
        let fields = environment
            .browse(ReflectedField::NAME, field_ids)
            .read(environment, &["id", "field_description", "ttype"])
            .await?;
        let fields: HashMap<i64, (Json, String)> = fields
            .iter()
            .filter_map(|row| {
                Some((
                    row.get("id").and_then(Value::as_integer)?,
                    (
                        ChatterValues::json(row.get("field_description")),
                        row.get("ttype").and_then(Value::as_text)?.to_owned(),
                    ),
                ))
            })
            .collect();
        let mut tracking: HashMap<i64, Vec<Json>> = HashMap::new();
        for value in &values {
            let Some(message_id) = value.get("mail_message_id").and_then(Value::as_integer) else {
                continue;
            };
            let (label, field_type) = value
                .get("field_id")
                .and_then(Value::as_integer)
                .and_then(|field_id| fields.get(&field_id).cloned())
                .unwrap_or((Json::Bool(false), "char".to_owned()));
            tracking.entry(message_id).or_default().push(json!({
                "id": ChatterValues::json(value.get("id")),
                "field_label": label,
                "field_type": field_type,
                "old_value": Self::side(value, "old", &field_type),
                "new_value": Self::side(value, "new", &field_type),
            }));
        }
        Ok(tracking)
    }

    fn side(value: &FieldValues, side: &str, field_type: &str) -> Json {
        let column = match field_type {
            "boolean" | "integer" => "integer",
            "float" | "monetary" => "float",
            "date" | "datetime" => "datetime",
            "text" | "html" => "text",
            _ => "char",
        };
        ChatterValues::json(value.get(&format!("{side}_value_{column}")))
    }
}
