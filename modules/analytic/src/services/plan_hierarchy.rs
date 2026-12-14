use std::collections::HashMap;

use crisol_core::{BoxFuture, Domain, DomainOperator, FieldValues, Order, Value};
use crisol_orm::{Environment, ModelSchema, OrmError, RecordObserver, SearchOptions};
use serde_json::json;

use crate::models::AnalyticPlan;

#[derive(Clone)]
struct PlanPlace {
    complete_name: String,
    root: i64,
}

pub struct PlanHierarchy;

impl PlanHierarchy {
    pub const SEPARATOR: &'static str = " / ";
    const CHANGING: [&'static str; 2] = ["name", "parent_id"];
    const FIELDS: [&'static str; 5] = [
        "name",
        "parent_id",
        "parent_path",
        "complete_name",
        "root_id",
    ];

    async fn refresh(environment: &mut Environment, ids: Vec<i64>) -> Result<(), OrmError> {
        environment
            .as_superuser(async |environment| {
                let tree = environment
                    .search_read(
                        AnalyticPlan::NAME,
                        &Domain::condition("id", DomainOperator::ChildOf, json!(ids)),
                        &Self::FIELDS,
                        &SearchOptions::new().order(Order::by("parent_path")),
                    )
                    .await?;
                let mut places = Self::outside_parents(environment, &tree).await?;
                for row in &tree {
                    let id = row
                        .get(ModelSchema::ID)
                        .and_then(Value::as_integer)
                        .unwrap_or_default();
                    let own = row.get("name").and_then(Value::as_text).unwrap_or_default();
                    let place = match row
                        .get("parent_id")
                        .and_then(Value::as_integer)
                        .and_then(|parent| places.get(&parent))
                    {
                        Some(parent) => PlanPlace {
                            complete_name: format!(
                                "{}{}{own}",
                                parent.complete_name,
                                Self::SEPARATOR
                            ),
                            root: parent.root,
                        },
                        None => PlanPlace {
                            complete_name: own.to_owned(),
                            root: id,
                        },
                    };
                    let unchanged = row.get("complete_name").and_then(Value::as_text)
                        == Some(place.complete_name.as_str())
                        && row.get("root_id").and_then(Value::as_integer) == Some(place.root);
                    if !unchanged {
                        environment
                            .browse(AnalyticPlan::NAME, vec![id])
                            .write(
                                environment,
                                FieldValues::new()
                                    .with("complete_name", place.complete_name.as_str())
                                    .with("root_id", place.root),
                            )
                            .await?;
                    }
                    places.insert(id, place);
                }
                Ok(())
            })
            .await
    }

    async fn outside_parents(
        environment: &mut Environment,
        tree: &[FieldValues],
    ) -> Result<HashMap<i64, PlanPlace>, OrmError> {
        let inside: Vec<i64> = tree
            .iter()
            .filter_map(|row| row.get(ModelSchema::ID).and_then(Value::as_integer))
            .collect();
        let outside: Vec<i64> = tree
            .iter()
            .filter_map(|row| row.get("parent_id").and_then(Value::as_integer))
            .filter(|parent| !inside.contains(parent))
            .collect();
        let mut places = HashMap::new();
        if outside.is_empty() {
            return Ok(places);
        }
        for row in environment
            .browse(AnalyticPlan::NAME, outside)
            .read(environment, &["complete_name", "root_id"])
            .await?
        {
            let Some(id) = row.get(ModelSchema::ID).and_then(Value::as_integer) else {
                continue;
            };
            places.insert(
                id,
                PlanPlace {
                    complete_name: row
                        .get("complete_name")
                        .and_then(Value::as_text)
                        .unwrap_or_default()
                        .to_owned(),
                    root: row.get("root_id").and_then(Value::as_integer).unwrap_or(id),
                },
            );
        }
        Ok(places)
    }
}

impl RecordObserver for PlanHierarchy {
    fn observes(&self, schema: &ModelSchema) -> bool {
        schema.name() == AnalyticPlan::NAME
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
