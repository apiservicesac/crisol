use crisol_core::{BoxFuture, Domain, DomainOperator, FieldValues, Order, Value};
use crisol_loader::Language;
use crisol_module_base::services::HierarchyNames;
use crisol_orm::{Environment, ModelSchema, OrmError, RecordObserver, SearchOptions};
use serde_json::json;

use crate::models::AnalyticPlan;

/// Keeps each plan's root and its full path in every language.
pub struct PlanHierarchy;

impl PlanHierarchy {
    const CHANGING: [&'static str; 2] = ["name", "parent_id"];
    const ACTIVE: &'static str = "active";

    async fn refresh(environment: &mut Environment, ids: Vec<i64>) -> Result<(), OrmError> {
        Self::refresh_roots(environment, &ids).await?;
        HierarchyNames::refresh(environment, AnalyticPlan::NAME, ids).await
    }

    async fn refresh_roots(environment: &mut Environment, ids: &[i64]) -> Result<(), OrmError> {
        environment
            .as_superuser(async |environment| {
                let tree = environment
                    .search_read(
                        AnalyticPlan::NAME,
                        &Domain::condition(ModelSchema::ID, DomainOperator::ChildOf, json!(ids)),
                        &["parent_path", "root_id"],
                        &SearchOptions::new().order(Order::by("parent_path")),
                    )
                    .await?;
                for row in tree {
                    let id = row
                        .get(ModelSchema::ID)
                        .and_then(Value::as_integer)
                        .unwrap_or_default();
                    let root = row
                        .get("parent_path")
                        .and_then(Value::as_text)
                        .and_then(|path| path.split('/').next())
                        .and_then(|first| first.parse::<i64>().ok())
                        .unwrap_or(id);
                    if row.get("root_id").and_then(Value::as_integer) != Some(root) {
                        environment
                            .browse(AnalyticPlan::NAME, vec![id])
                            .write(environment, FieldValues::new().with("root_id", root))
                            .await?;
                    }
                }
                Ok(())
            })
            .await
    }
}

impl RecordObserver for PlanHierarchy {
    fn observes(&self, schema: &ModelSchema) -> bool {
        schema.name() == AnalyticPlan::NAME || schema.name() == Language::NAME
    }

    fn previous_fields(&self, _schema: &ModelSchema) -> Vec<String> {
        Vec::new()
    }

    fn created<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
        _values: &'a [FieldValues],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            if model == AnalyticPlan::NAME {
                Self::refresh(environment, ids.to_vec()).await
            } else {
                HierarchyNames::refresh_all(environment, AnalyticPlan::NAME).await
            }
        })
    }

    fn written<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        previous: &'a [FieldValues],
        values: &'a FieldValues,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            if model == Language::NAME {
                if values.get(Self::ACTIVE) == Some(&Value::Boolean(true)) {
                    return HierarchyNames::refresh_all(environment, AnalyticPlan::NAME).await;
                }
                return Ok(());
            }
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
