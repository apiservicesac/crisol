use std::collections::BTreeSet;

use crisol_core::{FieldComputation, FieldDefinition, FieldValues, Value};

use super::{ComputeRunner, DefaultResolver, ReadExecutor};
use crate::{DependencyPath, Environment, ModelSchema, OrmError};

/// What changing one field of a form changes in the others, before saving
/// (Odoo's `onchange`): the inverse of the changed field when it has one (and those of the fields it gives),
/// then every computed field of the record whose dependencies changed, in
/// dependency order, from the form's values. Without a changed field, the
/// form is a new record: the defaults of the fields it lacks, then every
/// computed field it lacks. Paths through many2one fields read the linked
/// records. Nothing is written.
pub struct OnchangeExecutor;

impl OnchangeExecutor {
    pub async fn onchange(
        environment: &mut Environment,
        model: &str,
        values: FieldValues,
        changed_field: Option<&str>,
    ) -> Result<FieldValues, OrmError> {
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let given: BTreeSet<String> = values.field_names().map(str::to_owned).collect();
        let mut record = values;
        let mut result = FieldValues::new();
        let mut dirty: BTreeSet<String> = BTreeSet::new();
        let ids: Vec<i64> = record
            .get(ModelSchema::ID)
            .and_then(Value::as_integer)
            .into_iter()
            .collect();
        match changed_field {
            Some(changed_field) => {
                dirty.insert(changed_field.to_owned());
                let mut inverted: Vec<String> = Vec::new();
                let mut pending = vec![changed_field.to_owned()];
                while let Some(field_name) = pending.pop() {
                    let Some(FieldComputation::SameRecord {
                        inverse: Some(inverse),
                        ..
                    }) = &schema.field(&field_name)?.computation
                    else {
                        continue;
                    };
                    if inverted.contains(&field_name) {
                        continue;
                    }
                    inverted.push(field_name);
                    let produced =
                        ComputeRunner::inverse(environment, schema, inverse, &ids, &record).await?;
                    for (produced_name, value) in produced.iter() {
                        record.insert(produced_name, value.clone());
                        result.insert(produced_name, value.clone());
                        dirty.insert(produced_name.to_owned());
                        pending.push(produced_name.to_owned());
                    }
                }
            }
            None => {
                let defaults = DefaultResolver::prepare(environment, model).await?;
                defaults.apply_links(schema, &mut record);
                defaults.apply(schema, &mut record);
                for (field_name, value) in record.iter() {
                    if !given.contains(field_name) {
                        result.insert(field_name, value.clone());
                    }
                }
            }
        }
        for field in Self::computed_in_order(schema) {
            let Some(FieldComputation::SameRecord { depends, .. }) = &field.computation else {
                continue;
            };
            let triggered = match changed_field {
                Some(changed_field) => {
                    field.name != changed_field
                        && depends
                            .iter()
                            .any(|depend| dirty.contains(DependencyPath::first_hop(depend)))
                }
                None => !given.contains(&field.name),
            };
            if !triggered {
                continue;
            }
            let mut input = record.clone();
            for depend in depends
                .iter()
                .filter(|depend| depend.contains(DependencyPath::SEPARATOR))
            {
                let value = Self::through_link(environment, schema, &record, depend).await?;
                input.insert(depend, value);
            }
            let value = ComputeRunner::compute(environment, model, field, &[input])
                .await?
                .pop()
                .unwrap_or(Value::Null);
            if record.get(&field.name) != Some(&value) {
                result.insert(&field.name, value.clone());
                dirty.insert(field.name.clone());
            }
            record.insert(&field.name, value);
        }
        Ok(result)
    }

    /// Every field computed from its record, each after the computed fields
    /// it depends on.
    fn computed_in_order(schema: &ModelSchema) -> Vec<&FieldDefinition> {
        let mut pending: Vec<&FieldDefinition> = schema
            .fields()
            .iter()
            .filter(|field| matches!(field.computation, Some(FieldComputation::SameRecord { .. })))
            .collect();
        let mut ordered = Vec::with_capacity(pending.len());
        while !pending.is_empty() {
            let position = pending
                .iter()
                .position(|field| {
                    let Some(FieldComputation::SameRecord { depends, .. }) = &field.computation
                    else {
                        return true;
                    };
                    !depends.iter().any(|depend| {
                        pending.iter().any(|other| {
                            other.name == DependencyPath::first_hop(depend)
                                && other.name != field.name
                        })
                    })
                })
                .unwrap_or(0);
            ordered.push(pending.remove(position));
        }
        ordered
    }

    /// The value of a path dependency (`"parent_id.lang"`) for the linked
    /// record the form points to.
    async fn through_link(
        environment: &mut Environment,
        schema: &ModelSchema,
        record: &FieldValues,
        dependency: &str,
    ) -> Result<Value, OrmError> {
        let link = DependencyPath::first_hop(dependency);
        let rest = &dependency[link.len() + 1..];
        let (Some(comodel), Some(id)) = (
            schema.field(link)?.kind.comodel(),
            record.get(link).and_then(Value::as_integer),
        ) else {
            return Ok(Value::Null);
        };
        let rows = ReadExecutor::read_dependencies(environment, comodel, &[id], &[rest]).await?;
        Ok(rows
            .first()
            .and_then(|row| row.get(rest))
            .cloned()
            .unwrap_or(Value::Null))
    }
}
