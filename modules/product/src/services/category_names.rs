use crisol_core::{BoxFuture, Domain, DomainOperator, FieldValues, Order, Value};
use crisol_orm::{Environment, ModelSchema, OrmError, RecordObserver, SearchOptions};
use serde_json::json;

use crate::models::Category;

pub struct CategoryNames;

impl CategoryNames {
    pub const SEPARATOR: &'static str = " / ";
    const CHANGING: [&'static str; 2] = ["name", "parent_id"];

    async fn refresh(environment: &mut Environment, ids: Vec<i64>) -> Result<(), OrmError> {
        environment
            .as_superuser(async |environment| {
                let tree = environment
                    .search_read(
                        Category::NAME,
                        &Domain::condition("id", DomainOperator::ChildOf, json!(ids)),
                        &["name", "parent_id", "parent_path", "complete_name"],
                        &SearchOptions::new().order(Order::by("parent_path")),
                    )
                    .await?;
                let mut names: std::collections::HashMap<i64, String> =
                    std::collections::HashMap::new();
                let outside: Vec<i64> = tree
                    .iter()
                    .filter_map(|row| row.get("parent_id").and_then(Value::as_integer))
                    .filter(|parent| {
                        !tree
                            .iter()
                            .any(|row| row.get("id").and_then(Value::as_integer) == Some(*parent))
                    })
                    .collect();
                if !outside.is_empty() {
                    for row in environment
                        .browse(Category::NAME, outside)
                        .read(environment, &["complete_name"])
                        .await?
                    {
                        if let (Some(id), Some(name)) = (
                            row.get("id").and_then(Value::as_integer),
                            row.get("complete_name").and_then(Value::as_text),
                        ) {
                            names.insert(id, name.to_owned());
                        }
                    }
                }
                for row in &tree {
                    let id = row
                        .get("id")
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
                            .browse(Category::NAME, vec![id])
                            .write(
                                environment,
                                FieldValues::new().with("complete_name", full.as_str()),
                            )
                            .await?;
                    }
                    names.insert(id, full);
                }
                Ok(())
            })
            .await
    }
}

impl RecordObserver for CategoryNames {
    fn observes(&self, schema: &ModelSchema) -> bool {
        schema.name() == Category::NAME
    }

    fn previous_fields(&self, _schema: &ModelSchema) -> Vec<String> {
        Vec::new()
    }

    fn created<'a>(
        &'a self,
        environment: &'a mut Environment,
        _model: &'a str,
        ids: &'a [i64],
        _values: &'a [FieldValues],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::refresh(environment, ids.to_vec()))
    }

    fn written<'a>(
        &'a self,
        environment: &'a mut Environment,
        _model: &'a str,
        previous: &'a [FieldValues],
        values: &'a FieldValues,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            if !Self::CHANGING.iter().any(|field| values.contains(field)) {
                return Ok(());
            }
            let ids = previous
                .iter()
                .filter_map(|row| row.get(ModelSchema::ID).and_then(Value::as_integer))
                .collect();
            Self::refresh(environment, ids).await
        })
    }

    fn unlinking<'a>(
        &'a self,
        _environment: &'a mut Environment,
        _model: &'a str,
        _ids: &'a [i64],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async { Ok(()) })
    }
}
