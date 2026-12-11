use std::collections::VecDeque;

use crisol_core::{FieldComputation, FieldDefinition, FieldValues, InverseSource};

use super::{ComputeRunner, ValuesValidator};
use crate::{DependencyPath, Environment, ModelSchema, OrmError};

pub(crate) struct InverseApplier;

impl InverseApplier {
    pub(crate) fn missing_inputs(schema: &ModelSchema, values: &FieldValues) -> Vec<String> {
        let mut missing: Vec<String> = Vec::new();
        let mut pending: Vec<&FieldDefinition> = schema
            .fields()
            .iter()
            .filter(|field| values.contains(&field.name) && Self::inverse_of(field).is_some())
            .collect();
        let mut visited: Vec<&str> = Vec::new();
        while let Some(field) = pending.pop() {
            if visited.contains(&field.name.as_str()) {
                continue;
            }
            visited.push(&field.name);
            let Some(FieldComputation::SameRecord { depends, .. }) = &field.computation else {
                continue;
            };
            for dependency in depends {
                let input = DependencyPath::first_hop(dependency);
                let Ok(definition) = schema.field(input) else {
                    continue;
                };
                if ModelSchema::is_magic(input) {
                    continue;
                }
                if definition.has_column() {
                    if !values.contains(input) && !missing.iter().any(|name| name == input) {
                        missing.push(input.to_owned());
                    }
                } else if Self::inverse_of(definition).is_some() {
                    pending.push(definition);
                }
            }
        }
        missing
    }

    pub(crate) async fn apply(
        environment: &mut Environment,
        schema: &ModelSchema,
        ids: &[i64],
        values: &mut FieldValues,
    ) -> Result<(), OrmError> {
        let mut pending: VecDeque<&FieldDefinition> = schema
            .fields()
            .iter()
            .filter(|field| values.contains(&field.name) && Self::inverse_of(field).is_some())
            .collect();
        let mut remaining_runs = schema.fields().len() * 2;
        while let Some(field) = pending.pop_front() {
            let (Some(inverse), true) = (Self::inverse_of(field), remaining_runs > 0) else {
                continue;
            };
            remaining_runs -= 1;
            if !values.contains(&field.name) {
                continue;
            }
            let produced =
                ComputeRunner::inverse(environment, schema, inverse, ids, values).await?;
            ValuesValidator::check_writable(schema, &produced)?;
            if !Self::is_stored(field) {
                values.remove(&field.name);
            }
            for (field_name, value) in produced.iter() {
                values.insert(field_name, value.clone());
                let definition = schema.field(field_name)?;
                if definition.name != field.name && Self::inverse_of(definition).is_some() {
                    pending.push_back(definition);
                }
            }
        }
        Ok(())
    }

    fn inverse_of(field: &FieldDefinition) -> Option<&InverseSource> {
        match &field.computation {
            Some(FieldComputation::SameRecord {
                inverse: Some(inverse),
                ..
            }) => Some(inverse),
            _ => None,
        }
    }

    fn is_stored(field: &FieldDefinition) -> bool {
        matches!(
            field.computation,
            Some(FieldComputation::SameRecord { stored: true, .. })
        )
    }
}
