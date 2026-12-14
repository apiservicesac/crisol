use crisol_core::{BoxFuture, FieldValues, Value};
use crisol_loader::Language;
use crisol_module_base::services::HierarchyNames;
use crisol_orm::{Environment, ModelSchema, OrmError, RecordObserver};

use crate::models::Category;

/// Keeps the full path of categories in every language, also for a language turned on later.
pub struct CategoryNames;

impl CategoryNames {
    const CHANGING: [&'static str; 2] = ["name", "parent_id"];
    const ACTIVE: &'static str = "active";
}

impl RecordObserver for CategoryNames {
    fn observes(&self, schema: &ModelSchema) -> bool {
        schema.name() == Category::NAME || schema.name() == Language::NAME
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
            if model == Category::NAME {
                HierarchyNames::refresh(environment, Category::NAME, ids.to_vec()).await
            } else {
                HierarchyNames::refresh_all(environment, Category::NAME).await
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
                    return HierarchyNames::refresh_all(environment, Category::NAME).await;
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
            HierarchyNames::refresh(environment, Category::NAME, ids).await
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
