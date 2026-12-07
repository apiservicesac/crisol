use std::collections::HashMap;

use crisol_core::{Domain, DomainOperator, Value};
use serde_json::json;

use crate::{Environment, ModelSchema, OrmError, SearchOptions};

/// Display names of records: the value of the model's `rec_name`, or
/// `"<description> #<id>"` when the model has none. Archived records keep
/// their name; records outside the user's companies are left out.
pub(crate) struct DisplayNameResolver;

impl DisplayNameResolver {
    /// One query per model (plus one per hop when `rec_name` is delegated).
    pub(crate) async fn resolve(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
    ) -> Result<HashMap<i64, String>, OrmError> {
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let Some(rec_name) = &schema.rec_name else {
            return Ok(ids
                .iter()
                .map(|id| (*id, Self::fallback(schema, *id)))
                .collect());
        };
        let domain = Domain::condition(ModelSchema::ID, DomainOperator::In, json!(ids));
        let rows = environment
            .search_read(
                model,
                &domain,
                &[rec_name],
                &SearchOptions::new().include_archived(),
            )
            .await?;
        Ok(rows
            .iter()
            .filter_map(|row| {
                let id = row.get(ModelSchema::ID).and_then(Value::as_integer)?;
                let name = match row.get(rec_name) {
                    Some(Value::Text(text)) => text.clone(),
                    Some(Value::Null) | None => String::new(),
                    Some(other) => match other.to_json() {
                        serde_json::Value::String(text) => text,
                        json => json.to_string(),
                    },
                };
                Some((id, name))
            })
            .collect())
    }

    /// `ilike` on `rec_name` (every record when the query is blank), ordered as
    /// the model, returning `(id, display name)` pairs.
    pub(crate) async fn name_search(
        environment: &mut Environment,
        model: &str,
        query: &str,
        limit: i64,
    ) -> Result<Vec<(i64, String)>, OrmError> {
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let query = query.trim();
        let domain = match &schema.rec_name {
            Some(rec_name) if !query.is_empty() => {
                Domain::condition(rec_name, DomainOperator::InsensitiveLike, json!(query))
            }
            _ => Domain::all(),
        };
        let found = environment
            .search(model, &domain, &SearchOptions::new().limit(limit))
            .await?;
        let mut names = environment.display_names(model, found.ids()).await?;
        Ok(found
            .ids()
            .iter()
            .map(|id| (*id, names.remove(id).unwrap_or_default()))
            .collect())
    }

    fn fallback(schema: &ModelSchema, id: i64) -> String {
        format!("{} #{id}", schema.description)
    }
}
