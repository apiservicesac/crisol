use crisol_core::{
    ComputeSource, CrisolError, FieldComputation, FieldDefinition, FieldValues, InverseSource,
    Value,
};

use crate::sql::JsonValueReader;
use crate::{Environment, ModelSchema, OrmError, RecordSet};

/// Runs the computer and the inverse of a computed field, whatever their
/// source. A Rust type sees one record's values at a time; a method of the
/// model is called once for the whole batch with the environment, so it may
/// read and search other records:
///
/// - compute: `{"records": [{"id": 5, "rate": "1.5", ..}, ..]}` (the records'
///   dependency values, `id` false for records not created yet; the record
///   set holds the ids that exist) → one value per record, in order;
/// - inverse: `{"values": {..}}` (the values being written, the field's new
///   value among them; the record set holds the written records) → an object
///   with the values of other fields of the model to write as well.
pub struct ComputeRunner;

impl ComputeRunner {
    pub const RECORDS_ARGUMENT: &'static str = "records";
    pub const VALUES_ARGUMENT: &'static str = "values";

    /// The values of a computed field for records given by their dependency
    /// values (and `id` when they exist).
    pub async fn compute(
        environment: &mut Environment,
        model: &str,
        field: &FieldDefinition,
        records: &[FieldValues],
    ) -> Result<Vec<Value>, OrmError> {
        let Some(FieldComputation::SameRecord { computer, .. }) = &field.computation else {
            return Ok(vec![Value::Null; records.len()]);
        };
        match computer {
            ComputeSource::Function(computer) => records
                .iter()
                .map(|record| computer.compute(record).map_err(OrmError::from))
                .collect(),
            ComputeSource::Method(method) => {
                if records.is_empty() {
                    return Ok(Vec::new());
                }
                let arguments = serde_json::json!({
                    Self::RECORDS_ARGUMENT: records.iter().map(FieldValues::to_json).collect::<Vec<_>>()
                });
                let answer = RecordSet::new(model, Self::existing_ids(records))
                    .call(environment, method, arguments)
                    .await?;
                let values = answer
                    .as_array()
                    .filter(|values| values.len() == records.len())
                    .ok_or_else(|| {
                        CrisolError::InvalidDefinition(format!(
                            "{model}.{method} must answer one value per record"
                        ))
                    })?;
                values
                    .iter()
                    .map(|value| JsonValueReader::read(&field.kind, value).map_err(OrmError::from))
                    .collect()
            }
        }
    }

    /// The values of other fields that writing a computed field gives.
    pub async fn inverse(
        environment: &mut Environment,
        schema: &ModelSchema,
        inverse: &InverseSource,
        ids: &[i64],
        values: &FieldValues,
    ) -> Result<FieldValues, OrmError> {
        match inverse {
            InverseSource::Function(inverse) => Ok(inverse.inverse(values)?),
            InverseSource::Method(method) => {
                let arguments = serde_json::json!({ Self::VALUES_ARGUMENT: values.to_json() });
                let answer = RecordSet::new(&schema.name, ids.to_vec())
                    .call(environment, method, arguments)
                    .await?;
                let object = answer.as_object().ok_or_else(|| {
                    CrisolError::InvalidDefinition(format!(
                        "{}.{method} must answer an object of field values",
                        schema.name
                    ))
                })?;
                let mut produced = FieldValues::new();
                for (field_name, value) in object {
                    let field = schema.field(field_name)?;
                    produced.insert(field_name, JsonValueReader::read(&field.kind, value)?);
                }
                Ok(produced)
            }
        }
    }

    fn existing_ids(records: &[FieldValues]) -> Vec<i64> {
        records
            .iter()
            .filter_map(|record| record.get(ModelSchema::ID).and_then(Value::as_integer))
            .collect()
    }
}
