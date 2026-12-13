use std::collections::HashMap;

use crisol_core::{FieldValues, Value};
use crisol_orm::{Environment, OrmError};
use serde_json::{Value as Json, json};

pub struct ChatterValues;

impl ChatterValues {
    pub async fn names(
        environment: &mut Environment,
        model: &str,
        rows: &[FieldValues],
        field: &str,
    ) -> Result<HashMap<i64, String>, OrmError> {
        let ids = Self::linked_ids(rows, field);
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        environment.display_names(model, &ids).await
    }

    pub fn linked_ids(rows: &[FieldValues], field: &str) -> Vec<i64> {
        let mut ids: Vec<i64> = rows
            .iter()
            .filter_map(|row| row.get(field).and_then(Value::as_integer))
            .collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    }

    pub fn ids(value: Option<&Value>) -> Vec<i64> {
        match value {
            Some(Value::Ids(ids)) => ids.clone(),
            _ => Vec::new(),
        }
    }

    pub fn pair(names: &HashMap<i64, String>, value: Option<&Value>) -> Json {
        match value.and_then(Value::as_integer) {
            Some(id) => json!([id, names.get(&id).cloned().unwrap_or_default()]),
            None => Json::Bool(false),
        }
    }

    pub fn json(value: Option<&Value>) -> Json {
        match value {
            None | Some(Value::Null) => Json::Bool(false),
            Some(value) => value.to_json(),
        }
    }
}
