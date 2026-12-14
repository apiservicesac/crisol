use std::collections::HashMap;

use crisol_core::{Domain, DomainOperator, FieldValues, Order, Value};
use crisol_loader::Language;
use crisol_orm::{Environment, ModelSchema, OrmError, SearchOptions};
use serde_json::json;

/// Keeps `complete_name` ("Goods / Textiles") of a nested model, in every active language.
pub struct HierarchyNames;

impl HierarchyNames {
    pub const SEPARATOR: &'static str = " / ";
    const FIELDS: [&'static str; 4] = ["name", "parent_id", "parent_path", "complete_name"];

    /// Recomputes the records and their descendants.
    pub async fn refresh(
        environment: &mut Environment,
        model: &str,
        ids: Vec<i64>,
    ) -> Result<(), OrmError> {
        if ids.is_empty() {
            return Ok(());
        }
        environment
            .as_superuser(async |environment| {
                for language in Self::languages(environment).await? {
                    environment
                        .in_language(&language, async |environment| {
                            Self::refresh_in_language(environment, model, &ids).await
                        })
                        .await?;
                }
                Ok(())
            })
            .await
    }

    /// Recomputes every record, for a language turned on after they were named.
    pub async fn refresh_all(environment: &mut Environment, model: &str) -> Result<(), OrmError> {
        let roots = environment
            .as_superuser(async |environment| {
                environment
                    .search(
                        model,
                        &Domain::equal("parent_id", json!(false)),
                        &SearchOptions::new(),
                    )
                    .await
            })
            .await?
            .ids()
            .to_vec();
        Self::refresh(environment, model, roots).await
    }

    async fn languages(environment: &mut Environment) -> Result<Vec<String>, OrmError> {
        let rows = environment
            .search_read(
                Language::NAME,
                &Domain::all(),
                &["code"],
                &SearchOptions::new(),
            )
            .await?;
        let codes: Vec<String> = rows
            .iter()
            .filter_map(|row| row.get("code").and_then(Value::as_text))
            .map(str::to_owned)
            .collect();
        Ok(if codes.is_empty() {
            vec![environment.context().language().to_owned()]
        } else {
            codes
        })
    }

    async fn refresh_in_language(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
    ) -> Result<(), OrmError> {
        let tree = environment
            .search_read(
                model,
                &Domain::condition(ModelSchema::ID, DomainOperator::ChildOf, json!(ids)),
                &Self::FIELDS,
                &SearchOptions::new().order(Order::by("parent_path")),
            )
            .await?;
        let mut names = Self::outside_parents(environment, model, &tree).await?;
        for row in &tree {
            let id = row
                .get(ModelSchema::ID)
                .and_then(Value::as_integer)
                .unwrap_or_default();
            let own = row.get("name").and_then(Value::as_text).unwrap_or_default();
            let full = match row
                .get("parent_id")
                .and_then(Value::as_integer)
                .and_then(|parent| names.get(&parent))
            {
                Some(parent) => format!("{parent}{}{own}", Self::SEPARATOR),
                None => own.to_owned(),
            };
            if row.get("complete_name").and_then(Value::as_text) != Some(full.as_str()) {
                environment
                    .browse(model, vec![id])
                    .write(
                        environment,
                        FieldValues::new().with("complete_name", full.as_str()),
                    )
                    .await?;
            }
            names.insert(id, full);
        }
        Ok(())
    }

    async fn outside_parents(
        environment: &mut Environment,
        model: &str,
        tree: &[FieldValues],
    ) -> Result<HashMap<i64, String>, OrmError> {
        let inside: Vec<i64> = tree
            .iter()
            .filter_map(|row| row.get(ModelSchema::ID).and_then(Value::as_integer))
            .collect();
        let outside: Vec<i64> = tree
            .iter()
            .filter_map(|row| row.get("parent_id").and_then(Value::as_integer))
            .filter(|parent| !inside.contains(parent))
            .collect();
        let mut names = HashMap::new();
        if outside.is_empty() {
            return Ok(names);
        }
        for row in environment
            .browse(model, outside)
            .read(environment, &["complete_name"])
            .await?
        {
            if let (Some(id), Some(name)) = (
                row.get(ModelSchema::ID).and_then(Value::as_integer),
                row.get("complete_name").and_then(Value::as_text),
            ) {
                names.insert(id, name.to_owned());
            }
        }
        Ok(names)
    }
}
