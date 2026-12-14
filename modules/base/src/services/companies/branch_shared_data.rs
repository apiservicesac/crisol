use std::collections::BTreeMap;

use crisol_core::{BoxFuture, Domain, DomainOperator, FieldValues, Value};
use crisol_orm::{Environment, ModelSchema, OrmError, RecordObserver, SearchOptions};
use serde_json::json;

use crate::models::Company;

pub struct BranchSharedData;

impl BranchSharedData {
    pub const SHARED_FIELDS: [&'static str; 9] = [
        "vat",
        "company_registry",
        "currency_id",
        "external_report_layout_id",
        "paperformat_id",
        "font",
        "primary_color",
        "secondary_color",
        "layout_background",
    ];
    const PARENT_FIELD: &'static str = "parent_id";
    const PATH_FIELD: &'static str = "parent_path";

    fn touches(values: &FieldValues) -> bool {
        values.contains(Self::PARENT_FIELD)
            || Self::SHARED_FIELDS
                .iter()
                .any(|field| values.contains(field))
    }

    fn has_parent(values: &FieldValues) -> bool {
        !matches!(
            values.get(Self::PARENT_FIELD),
            None | Some(Value::Null | Value::Boolean(false) | Value::Integer(0))
        )
    }

    fn root_of(row: &FieldValues) -> Option<(i64, i64)> {
        let id = row.get(ModelSchema::ID).and_then(Value::as_integer)?;
        let root = row
            .get(Self::PATH_FIELD)
            .and_then(Value::as_text)
            .and_then(|path| path.split('/').next())
            .and_then(|root| root.parse().ok())?;
        (root != id).then_some((id, root))
    }

    async fn share(environment: &mut Environment, ids: Vec<i64>) -> Result<(), OrmError> {
        environment
            .as_superuser(async |environment| {
                let domain =
                    Domain::condition(ModelSchema::ID, DomainOperator::ChildOf, json!(ids));
                let companies = environment
                    .search(Company::NAME, &domain, &SearchOptions::new())
                    .await?;
                let mut fields = vec![ModelSchema::ID, Self::PATH_FIELD];
                fields.extend(Self::SHARED_FIELDS);
                let rows = companies.read(environment, &fields).await?;
                let roots: BTreeMap<i64, i64> = rows.iter().filter_map(Self::root_of).collect();
                if roots.is_empty() {
                    return Ok(());
                }
                let mut root_ids: Vec<i64> = roots.values().copied().collect();
                root_ids.sort_unstable();
                root_ids.dedup();
                let sources: BTreeMap<i64, FieldValues> = environment
                    .browse(Company::NAME, root_ids)
                    .read(environment, &fields)
                    .await?
                    .into_iter()
                    .filter_map(|row| {
                        Some((row.get(ModelSchema::ID).and_then(Value::as_integer)?, row))
                    })
                    .collect();
                for row in &rows {
                    let Some((id, root)) = Self::root_of(row) else {
                        continue;
                    };
                    let Some(source) = sources.get(&root) else {
                        continue;
                    };
                    let mut changes = FieldValues::new();
                    for field in Self::SHARED_FIELDS {
                        let shared = source.get(field).cloned().unwrap_or(Value::Null);
                        if row.get(field).cloned().unwrap_or(Value::Null) != shared {
                            changes.insert(field, shared);
                        }
                    }
                    if !changes.is_empty() {
                        environment
                            .browse(Company::NAME, vec![id])
                            .write(environment, changes)
                            .await?;
                    }
                }
                Ok(())
            })
            .await
    }
}

impl RecordObserver for BranchSharedData {
    fn observes(&self, schema: &ModelSchema) -> bool {
        schema.name() == Company::NAME
    }

    fn previous_fields(&self, _schema: &ModelSchema) -> Vec<String> {
        Vec::new()
    }

    fn created<'a>(
        &'a self,
        environment: &'a mut Environment,
        _model: &'a str,
        ids: &'a [i64],
        values: &'a [FieldValues],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            let branches: Vec<i64> = ids
                .iter()
                .zip(values)
                .filter(|(_, values)| Self::has_parent(values))
                .map(|(id, _)| *id)
                .collect();
            if branches.is_empty() {
                return Ok(());
            }
            Self::share(environment, branches).await
        })
    }

    fn written<'a>(
        &'a self,
        environment: &'a mut Environment,
        _model: &'a str,
        previous: &'a [FieldValues],
        values: &'a FieldValues,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            if !Self::touches(values) {
                return Ok(());
            }
            let ids = previous
                .iter()
                .filter_map(|row| row.get(ModelSchema::ID).and_then(Value::as_integer))
                .collect();
            Self::share(environment, ids).await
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
