use std::collections::{BTreeMap, BTreeSet};

use crisol_core::{
    ComputeSource, FieldComputation, FieldDefinition, FieldKind, FieldPath, FieldValues, Value,
};
use sqlx::Row;

use super::PreparedRows;
use crate::records::{
    ComputeRunner, DefaultResolver, InverseApplier, LinkedValues, RelatedValues, RelationalValues,
    SelectionResolver, ValuesNormalizer, ValuesValidator,
};
use crate::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crate::{DependencyPath, Environment, ModelSchema, OrmError};

pub(crate) struct CreatePreparation;

impl CreatePreparation {
    pub(crate) async fn normalize(
        environment: &mut Environment,
        schema: &ModelSchema,
        rows: Vec<FieldValues>,
        normalizer: &mut ValuesNormalizer,
    ) -> Result<(Vec<FieldValues>, Vec<BTreeMap<String, FieldValues>>), OrmError> {
        let mut selections = SelectionResolver::new();
        let mut normalized = Vec::with_capacity(rows.len());
        let mut forwarded = Vec::with_capacity(rows.len());
        for mut row in rows {
            normalizer.normalize(environment, schema, &mut row).await?;
            ValuesValidator::check_writable(environment, schema, &row)?;
            selections.check(environment, schema, &row).await?;
            InverseApplier::apply(environment, schema, &[], &mut row).await?;
            forwarded.push(RelatedValues::split(schema, &mut row)?);
            normalized.push(row);
        }
        Ok((normalized, forwarded))
    }

    pub(crate) fn prepare_all(
        schema: &ModelSchema,
        defaults: &DefaultResolver,
        rows: Vec<FieldValues>,
    ) -> Result<PreparedRows, OrmError> {
        let mut prepared = PreparedRows {
            rows: Vec::with_capacity(rows.len()),
            relational: Vec::with_capacity(rows.len()),
            given: Vec::with_capacity(rows.len()),
        };
        for row in rows {
            let (row, relations, names) = Self::prepare(schema, defaults, row)?;
            prepared.rows.push(row);
            prepared.relational.push(relations);
            prepared.given.push(names);
        }
        Ok(prepared)
    }

    pub(crate) async fn path_inputs(
        environment: &mut Environment,
        schema: &ModelSchema,
        rows: &[FieldValues],
    ) -> Result<Vec<FieldValues>, OrmError> {
        let mut inputs = vec![FieldValues::new(); rows.len()];
        let mut paths: BTreeSet<&FieldPath> = BTreeSet::new();
        for field in schema.same_record_computed_fields() {
            if let Some(FieldComputation::SameRecord { depends, .. }) = &field.computation {
                paths.extend(depends.iter().filter(|depend| depend.is_nested()));
            }
        }
        for path in paths {
            let link = path.first();
            let (Some(rest), Some(comodel)) =
                (path.after_first(), schema.field(link)?.kind.comodel())
            else {
                continue;
            };
            let linked = LinkedValues::read(environment, comodel, rows, link, &rest).await?;
            for (row, input) in rows.iter().zip(inputs.iter_mut()) {
                input.insert(path.as_str(), linked.of(row));
            }
        }
        Ok(inputs)
    }

    fn prepare(
        schema: &ModelSchema,
        defaults: &DefaultResolver,
        mut row: FieldValues,
    ) -> Result<(FieldValues, RelationalValues, Vec<String>), OrmError> {
        defaults.apply_links(schema, &mut row);
        let mut relations = RelationalValues {
            children: Vec::new(),
            links: Vec::new(),
            contents: Vec::new(),
        };
        for field in schema.fields().iter().filter(|field| !field.has_column()) {
            match (row.remove(&field.name), &field.kind) {
                (None, _) => {}
                (Some(Value::Children(children)), FieldKind::One2many { .. }) => {
                    relations.children.push((field.name.clone(), children));
                }
                (Some(Value::Ids(ids)), FieldKind::Many2many { .. }) => {
                    relations.links.push((field.name.clone(), ids))
                }
                (Some(Value::Text(reference)), kind) if kind.is_binary() => {
                    relations
                        .contents
                        .push((field.name.clone(), Some(reference)));
                }
                (Some(Value::Null), kind) if kind.is_binary() => {}
                (Some(other), _) => {
                    return Err(OrmError::unsupported_value(
                        &schema.name,
                        &field.name,
                        &other,
                    ));
                }
            }
        }
        let given: Vec<String> = row.field_names().map(str::to_owned).collect();
        defaults.apply(schema, &mut row);
        Ok((row, relations, given))
    }

    pub(crate) async fn fill_related(
        environment: &mut Environment,
        schema: &ModelSchema,
        rows: &mut [FieldValues],
        given: &[Vec<String>],
    ) -> Result<BTreeSet<String>, OrmError> {
        let registry = environment.registry().clone();
        let mut filled = BTreeSet::new();
        for trigger in registry.related_triggers(&schema.name) {
            if trigger.hop != 0 || trigger.model != schema.name {
                continue;
            }
            let field = schema.field(&trigger.field)?;
            let Some(related) = &field.related else {
                continue;
            };
            let link = schema.field(&trigger.watched_field)?;
            let (Some(rest), Some(comodel)) = (related.path.after_first(), link.kind.comodel())
            else {
                continue;
            };
            let target =
                DependencyPath::definition(&registry.models, registry.model(comodel)?, &rest)?;
            if link.is_computed()
                || field.translation.is_translated()
                || target.translation.is_translated()
            {
                continue;
            }
            let linked = LinkedValues::read(environment, comodel, rows, &link.name, &rest).await?;
            for (row, names) in rows.iter_mut().zip(given) {
                if !names.contains(&field.name) {
                    let value = linked.of(row);
                    row.insert(&field.name, value);
                }
            }
            filled.insert(field.name.clone());
        }
        Ok(filled)
    }

    pub(crate) async fn allocate_ids(
        environment: &mut Environment,
        schema: &ModelSchema,
        rows: &mut [FieldValues],
    ) -> Result<bool, OrmError> {
        let computers: Vec<bool> = schema
            .same_record_computed_fields()
            .filter_map(|field| match &field.computation {
                Some(FieldComputation::SameRecord {
                    depends, computer, ..
                }) if depends
                    .iter()
                    .any(|depend| depend.as_str() == ModelSchema::ID) =>
                {
                    Some(matches!(computer, ComputeSource::Method(_)))
                }
                _ => None,
            })
            .collect();
        if computers.is_empty() || computers.contains(&true) {
            return Ok(false);
        }
        let mut parameters = SqlParameters::new();
        let table = parameters.push_text(&SqlIdentifier::quote(&schema.table)?);
        let column = parameters.push_text(ModelSchema::ID);
        let count =
            parameters.push_value(&FieldKind::Integer, &Value::Integer(rows.len() as i64))?;
        let sql = format!(
            "SELECT nextval(pg_get_serial_sequence({table}, {column})) FROM generate_series(1, {count})"
        );
        let allocated = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        for (row, allocated) in rows.iter_mut().zip(allocated) {
            row.insert(
                ModelSchema::ID,
                Value::Integer(allocated.try_get::<i64, _>(0)?),
            );
        }
        Ok(true)
    }

    pub(crate) async fn compute_missing(
        environment: &mut Environment,
        schema: &ModelSchema,
        rows: &mut [FieldValues],
        given: &[Vec<String>],
        path_inputs: Vec<FieldValues>,
    ) -> Result<(), OrmError> {
        let fields: Vec<&FieldDefinition> = schema.same_record_computed_fields().collect();
        if fields.is_empty() {
            return Ok(());
        }
        let mut inputs: Vec<FieldValues> = rows
            .iter()
            .zip(path_inputs)
            .map(|(row, paths)| {
                let mut input = row.clone();
                for (path, value) in paths.iter() {
                    input.insert(path, value.clone());
                }
                input
            })
            .collect();
        for field in fields {
            let missing: Vec<usize> = (0..rows.len())
                .filter(|position| !given[*position].contains(&field.name))
                .collect();
            if missing.is_empty() {
                continue;
            }
            let values = if missing.len() == rows.len() {
                ComputeRunner::compute(environment, &schema.name, field, &inputs).await?
            } else {
                let subset: Vec<FieldValues> = missing
                    .iter()
                    .map(|position| inputs[*position].clone())
                    .collect();
                ComputeRunner::compute(environment, &schema.name, field, &subset).await?
            };
            for (position, value) in missing.into_iter().zip(values) {
                inputs[position].insert(&field.name, value.clone());
                rows[position].insert(&field.name, value);
            }
        }
        Ok(())
    }
}
