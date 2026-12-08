use std::collections::BTreeSet;

use crisol_core::{FieldComputation, FieldDefinition, FieldValues, InverseSource, Value};

use super::{ComputeRunner, DefaultResolver, ReadExecutor};
use crate::{DependencyPath, Environment, ModelSchema, OrmError};

/// What changing one field of a form changes in the others, before saving
/// (Odoo's `onchange`): the inverse of the changed field when it has one (and those of the fields it gives),
/// then the onchange methods watching the fields changed so far (each once,
/// Odoo's `@api.onchange`), then the related fields whose link changed, then every computed field of the record whose dependencies changed, in
/// dependency order, from the form's values. Without a changed field, the
/// form is a new record: the defaults of the fields it lacks, then every
/// related and computed field it lacks. Paths through many2one fields read the linked
/// records. Nothing is written.
pub(crate) struct OnchangeExecutor;

impl OnchangeExecutor {
    pub(crate) async fn onchange(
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
                Self::apply_inverses(
                    environment,
                    schema,
                    changed_field,
                    &ids,
                    &mut record,
                    &mut result,
                    &mut dirty,
                )
                .await?;
                Self::run_onchange_methods(
                    environment,
                    schema,
                    &ids,
                    &mut record,
                    &mut result,
                    &mut dirty,
                )
                .await?;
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
        Self::refresh_related(
            environment,
            schema,
            changed_field,
            &given,
            &mut record,
            &mut result,
            &mut dirty,
        )
        .await?;
        Self::recompute(
            environment,
            schema,
            changed_field,
            &given,
            &mut record,
            &mut result,
            &mut dirty,
        )
        .await?;
        Ok(result)
    }

    /// Runs the inverse of the changed field, then those of the fields it
    /// gives, each once.
    async fn apply_inverses(
        environment: &mut Environment,
        schema: &ModelSchema,
        changed_field: &str,
        ids: &[i64],
        record: &mut FieldValues,
        result: &mut FieldValues,
        dirty: &mut BTreeSet<String>,
    ) -> Result<(), OrmError> {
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
                ComputeRunner::inverse(environment, schema, inverse, ids, record).await?;
            for (produced_name, value) in produced.iter() {
                record.insert(produced_name, value.clone());
                result.insert(produced_name, value.clone());
                dirty.insert(produced_name.to_owned());
                pending.push(produced_name.to_owned());
            }
        }
        Ok(())
    }

    /// Computes, in dependency order, the computed fields whose
    /// dependencies changed (every one the form lacks for a new record).
    async fn recompute(
        environment: &mut Environment,
        schema: &ModelSchema,
        changed_field: Option<&str>,
        given: &BTreeSet<String>,
        record: &mut FieldValues,
        result: &mut FieldValues,
        dirty: &mut BTreeSet<String>,
    ) -> Result<(), OrmError> {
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
                let value = Self::through_link(environment, schema, record, depend).await?;
                input.insert(depend, value);
            }
            let value = ComputeRunner::compute(environment, &schema.name, field, &[input])
                .await?
                .pop()
                .unwrap_or(Value::Null);
            if record.get(&field.name) != Some(&value) {
                result.insert(&field.name, value.clone());
                dirty.insert(field.name.clone());
            }
            record.insert(&field.name, value);
        }
        Ok(())
    }

    /// Runs each onchange method watching a changed field, once, with the
    /// form's values; the values it answers join the form and may run
    /// other onchange methods.
    async fn run_onchange_methods(
        environment: &mut Environment,
        schema: &ModelSchema,
        ids: &[i64],
        record: &mut FieldValues,
        result: &mut FieldValues,
        dirty: &mut BTreeSet<String>,
    ) -> Result<(), OrmError> {
        let mut ran: BTreeSet<String> = BTreeSet::new();
        loop {
            let Some(onchange) = schema.onchanges.iter().find(|onchange| {
                !ran.contains(&onchange.method)
                    && dirty.iter().any(|field_name| onchange.watches(field_name))
            }) else {
                return Ok(());
            };
            ran.insert(onchange.method.clone());
            let method = InverseSource::Method(onchange.method.clone());
            let produced =
                ComputeRunner::inverse(environment, schema, &method, ids, record).await?;
            for (field_name, value) in produced.iter() {
                if record.get(field_name) == Some(value) {
                    continue;
                }
                record.insert(field_name, value.clone());
                result.insert(field_name, value.clone());
                dirty.insert(field_name.to_owned());
            }
        }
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
    /// The related fields (not delegated) whose link the form changed, or
    /// that a new record lacks: their value read through the link, as Odoo
    /// computes related fields in a form.
    async fn refresh_related(
        environment: &mut Environment,
        schema: &ModelSchema,
        changed_field: Option<&str>,
        given: &BTreeSet<String>,
        record: &mut FieldValues,
        result: &mut FieldValues,
        dirty: &mut BTreeSet<String>,
    ) -> Result<(), OrmError> {
        for field in schema.fields() {
            let Some(related) = field
                .related
                .as_ref()
                .filter(|related| related.delegated_through.is_none() && related.path.len() > 1)
            else {
                continue;
            };
            let triggered = match changed_field {
                Some(_) => dirty.contains(related.link()) && field.name != related.link(),
                None => !given.contains(&field.name),
            };
            if !triggered {
                continue;
            }
            let value =
                Self::through_link(environment, schema, record, &related.path.join(".")).await?;
            if record.get(&field.name) != Some(&value) {
                result.insert(&field.name, value.clone());
                dirty.insert(field.name.clone());
            }
            record.insert(&field.name, value);
        }
        Ok(())
    }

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
