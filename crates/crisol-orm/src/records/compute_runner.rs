use crisol_core::{
    ComputeSource, CrisolError, FieldComputation, FieldDefinition, FieldValues, InverseSource,
    Value,
};

use crate::{ComputeArguments, Environment, ModelSchema, OrmError, RecordSet};

pub(crate) struct ComputeRunner;

impl ComputeRunner {
    pub(crate) async fn compute(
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
                    ComputeArguments::RECORDS: records.iter().map(FieldValues::to_json).collect::<Vec<_>>()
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
                    .map(|value| Value::from_json(&field.kind, value).map_err(OrmError::from))
                    .collect()
            }
        }
    }

    pub(crate) async fn inverse(
        environment: &mut Environment,
        schema: &ModelSchema,
        inverse: &InverseSource,
        ids: &[i64],
        values: &FieldValues,
    ) -> Result<FieldValues, OrmError> {
        match inverse {
            InverseSource::Function(inverse) => Ok(inverse.inverse(values)?),
            InverseSource::Method(method) => {
                let arguments = serde_json::json!({ ComputeArguments::VALUES: values.to_json() });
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
                    produced.insert(field_name, Value::from_json(&field.kind, value)?);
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
