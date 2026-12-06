use crisol_core::{CrisolError, FieldComputation, FieldValues};

use super::ValuesValidator;
use crate::{DependencyPath, ModelSchema};

/// Runs the inverses of the computed fields being written (Odoo's
/// `inverse=`): their values are checked, the values each inverse gives
/// join the write, and fields without a column leave it. An inverse reads
/// the values it is given; `missing_inputs` names the stored fields it
/// depends on that a write lacks, which the writer reads from each record
/// first, as Odoo's inverse methods see their record.
pub struct InverseApplier;

impl InverseApplier {
    /// The stored fields the inverses of the written fields depend on and the
    /// values lack.
    pub fn missing_inputs(schema: &ModelSchema, values: &FieldValues) -> Vec<String> {
        let mut missing: Vec<String> = Vec::new();
        for field in schema.fields() {
            let Some(FieldComputation::SameRecord {
                inverse: Some(_),
                depends,
                ..
            }) = &field.computation
            else {
                continue;
            };
            if !values.contains(&field.name) {
                continue;
            }
            for dependency in depends {
                let input = DependencyPath::first_hop(dependency);
                let stored = schema
                    .field(input)
                    .is_ok_and(|definition| definition.has_column());
                if stored && !values.contains(input) && !missing.iter().any(|name| name == input) {
                    missing.push(input.to_owned());
                }
            }
        }
        missing
    }

    pub fn apply(schema: &ModelSchema, values: &mut FieldValues) -> Result<(), CrisolError> {
        for field in schema.fields() {
            let Some(FieldComputation::SameRecord {
                inverse: Some(inverse),
                stored,
                ..
            }) = &field.computation
            else {
                continue;
            };
            if !values.contains(&field.name) {
                continue;
            }
            let produced = inverse.inverse(values)?;
            ValuesValidator::check_writable(schema, &produced)?;
            if !stored {
                values.remove(&field.name);
            }
            for (field_name, value) in produced.iter() {
                values.insert(field_name, value.clone());
            }
        }
        Ok(())
    }
}
