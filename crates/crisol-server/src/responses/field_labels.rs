use std::collections::HashMap;

use crisol_core::{Domain, FieldDefinition, Value};
use crisol_loader::{ReflectedField, ReflectedSelection};
use crisol_orm::{Environment, ModelSchema, SearchOptions};
use serde_json::json;

use crate::ApiError;

#[derive(Debug, Default)]
pub struct FieldLabels {
    fields: HashMap<String, (String, String)>,
    options: HashMap<(String, String), String>,
}

impl FieldLabels {
    pub async fn load(
        environment: &mut Environment,
        schema: &ModelSchema,
    ) -> Result<Self, ApiError> {
        let mut labels = Self::default();
        if environment
            .registry()
            .model(ReflectedSelection::NAME)
            .is_err()
        {
            return Ok(labels);
        }
        let domain = Domain::equal("model", json!(schema.name()));
        let rows = environment
            .search_read(
                ReflectedField::NAME,
                &domain,
                &["name", "field_description", "help"],
                &SearchOptions::new(),
            )
            .await?;
        let mut names_by_id = HashMap::with_capacity(rows.len());
        for row in &rows {
            let text = |field: &str| {
                row.get(field)
                    .and_then(Value::as_text)
                    .unwrap_or_default()
                    .to_owned()
            };
            if let Some(id) = row.get("id").and_then(Value::as_integer) {
                names_by_id.insert(id, text("name"));
            }
            labels
                .fields
                .insert(text("name"), (text("field_description"), text("help")));
        }
        let field_ids: Vec<i64> = names_by_id.keys().copied().collect();
        let domain = Domain::is_in("field_id", json!(field_ids));
        let options = environment
            .search_read(
                ReflectedSelection::NAME,
                &domain,
                &["field_id", "value", "name"],
                &SearchOptions::new(),
            )
            .await?;
        for option in &options {
            let field = option
                .get("field_id")
                .and_then(Value::as_integer)
                .and_then(|id| names_by_id.get(&id));
            let value = option.get("value").and_then(Value::as_text);
            let label = option.get("name").and_then(Value::as_text);
            if let (Some(field), Some(value), Some(label)) = (field, value, label) {
                labels
                    .options
                    .insert((field.clone(), value.to_owned()), label.to_owned());
            }
        }
        Ok(labels)
    }

    pub fn string<'a>(&'a self, field: &'a FieldDefinition) -> &'a str {
        self.fields
            .get(&field.name)
            .map_or(field.string.as_str(), |(string, _)| string.as_str())
    }

    pub fn help<'a>(&'a self, field: &'a FieldDefinition) -> &'a str {
        self.fields
            .get(&field.name)
            .map_or(field.help.as_str(), |(_, help)| help.as_str())
    }

    pub fn option<'a>(
        &'a self,
        field: &FieldDefinition,
        value: &str,
        fallback: &'a str,
    ) -> &'a str {
        self.options
            .get(&(field.name.clone(), value.to_owned()))
            .map_or(fallback, String::as_str)
    }
}
