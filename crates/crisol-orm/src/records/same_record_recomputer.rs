use std::collections::BTreeSet;

use crisol_core::{FieldComputation, FieldDefinition};

use super::{ComputeRunner, ReadExecutor};
use crate::sql::{ColumnValues, SqlIdentifier, SqlParameters, SqlStatement};
use crate::{DependencyPath, Environment, ModelSchema, OrmError};

/// Recomputes stored same-record fields whose dependencies changed: one read
/// of the dependencies, one compute batch per field, one UPDATE ... FROM
/// unnest(...).
pub(crate) struct SameRecordRecomputer;

impl SameRecordRecomputer {
    pub(crate) async fn recompute(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        changed: &BTreeSet<String>,
    ) -> Result<BTreeSet<String>, OrmError> {
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let targets = Self::affected_fields(schema.same_record_computed_fields(), changed);
        if targets.is_empty() || ids.is_empty() {
            return Ok(BTreeSet::new());
        }
        let mut dependencies: BTreeSet<&str> = BTreeSet::new();
        for field in &targets {
            if let Some(FieldComputation::SameRecord { depends, .. }) = &field.computation {
                dependencies.extend(depends.iter().map(String::as_str));
            }
        }
        dependencies.remove(ModelSchema::ID);
        let dependencies: Vec<&str> = dependencies.into_iter().collect();
        let mut records =
            ReadExecutor::read_dependencies(environment, model, ids, &dependencies).await?;
        let record_ids: Vec<i64> = records
            .iter()
            .map(|record| {
                record
                    .get(ModelSchema::ID)
                    .and_then(crisol_core::Value::as_integer)
                    .unwrap_or_default()
            })
            .collect();
        let mut columns = Vec::with_capacity(targets.len());
        for field in &targets {
            let values = ComputeRunner::compute(environment, model, field, &records).await?;
            let mut column = ColumnValues::for_kind(&field.kind)?;
            for (record, value) in records.iter_mut().zip(values) {
                column.push(&value)?;
                record.insert(&field.name, value);
            }
            columns.push(column);
        }
        let mut parameters = SqlParameters::new();
        let mut aliases = vec!["\"id\"".to_owned()];
        let mut arrays = vec![parameters.push_ids(&record_ids)];
        let mut assignments = Vec::new();
        for (field, values) in targets.iter().zip(columns) {
            let column = SqlIdentifier::quote(&field.name)?;
            assignments.push(format!("{column} = v.{column}"));
            aliases.push(column);
            arrays.push(parameters.push_array(values));
        }
        let sql = format!(
            "UPDATE {} t SET {} FROM unnest({}) AS v({}) WHERE t.\"id\" = v.\"id\"",
            SqlIdentifier::quote(&schema.table)?,
            assignments.join(", "),
            arrays.join(", "),
            aliases.join(", ")
        );
        environment
            .execute(SqlStatement::new(sql, parameters))
            .await?;
        Ok(targets.iter().map(|field| field.name.clone()).collect())
    }

    /// Computed fields depending on a changed field, including fields that
    /// depend on other computed fields of the same record; a field written
    /// itself keeps the written value.
    fn affected_fields<'a>(
        computed: impl Iterator<Item = &'a FieldDefinition>,
        changed: &BTreeSet<String>,
    ) -> Vec<&'a FieldDefinition> {
        let computed: Vec<&FieldDefinition> = computed.collect();
        let mut dirty: BTreeSet<&str> = changed.iter().map(String::as_str).collect();
        let mut selected: Vec<&FieldDefinition> = Vec::new();
        loop {
            let before = selected.len();
            for field in &computed {
                let Some(FieldComputation::SameRecord { depends, .. }) = &field.computation else {
                    continue;
                };
                let is_selected = selected.iter().any(|chosen| chosen.name == field.name)
                    || changed.contains(&field.name);
                if !is_selected
                    && depends
                        .iter()
                        .any(|depend| dirty.contains(DependencyPath::first_hop(depend)))
                {
                    dirty.insert(&field.name);
                    selected.push(field);
                }
            }
            if selected.len() == before {
                break;
            }
        }
        computed
            .into_iter()
            .filter(|field| selected.iter().any(|chosen| chosen.name == field.name))
            .collect()
    }
}
