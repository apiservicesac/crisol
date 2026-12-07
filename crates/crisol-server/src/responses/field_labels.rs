use std::collections::HashMap;

use crisol_core::{Domain, DomainOperator, FieldDefinition, Value};
use crisol_loader::ModelReflector;
use crisol_orm::{Environment, ModelSchema, SearchOptions};
use serde_json::json;

use crate::ApiError;

/// Labels, tooltips and option labels of a model's fields in the
/// environment's language, read from `ir.model.fields` and
/// `ir.model.fields.selection` (translated like any record). Fields that
/// are not reflected keep the labels of their definition.
#[derive(Debug, Default)]
pub struct FieldLabels {
    /// Field name → (label, tooltip).
    fields: HashMap<String, (String, String)>,
    /// (field name, option value) → option label.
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
            .model(ModelReflector::SELECTION_MODEL)
            .is_err()
        {
            return Ok(labels);
        }
        let domain = Domain::condition("model", DomainOperator::Equal, json!(schema.name));
        let rows = environment
            .search_read(
                ModelReflector::FIELD_MODEL,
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
        let domain = Domain::condition("field_id", DomainOperator::In, json!(field_ids));
        let options = environment
            .search_read(
                ModelReflector::SELECTION_MODEL,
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

    /// The label of a selection option, `fallback` (its declared label) when unknown.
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
