use crisol_core::{CrisolError, FieldValues, TypedModel};

use super::{CopyExecutor, ReadExecutor, UnlinkExecutor, WriteExecutor};
use crate::{Environment, NextMethod, Operation, OrmError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordSet {
    model: String,
    ids: Vec<i64>,
}

impl RecordSet {
    pub fn new(model: &str, ids: Vec<i64>) -> Self {
        Self {
            model: model.to_owned(),
            ids,
        }
    }

    pub fn model(&self) -> &str {
        &self.model
    }

    pub fn ids(&self) -> &[i64] {
        &self.ids
    }

    pub fn len(&self) -> usize {
        self.ids.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    pub async fn read(
        &self,
        environment: &mut Environment,
        field_names: &[&str],
    ) -> Result<Vec<FieldValues>, OrmError> {
        ReadExecutor::read(environment, &self.model, &self.ids, field_names).await
    }

    pub async fn read_as<T: TypedModel>(
        &self,
        environment: &mut Environment,
    ) -> Result<Vec<T>, OrmError> {
        if T::MODEL != self.model {
            return Err(CrisolError::Validation(format!(
                "cannot read `{}` records as `{}`",
                self.model,
                T::MODEL
            ))
            .into());
        }
        let records = self.read(environment, T::FIELD_NAMES).await?;
        Ok(records
            .iter()
            .map(T::from_values)
            .collect::<Result<_, _>>()?)
    }

    pub async fn write(
        &self,
        environment: &mut Environment,
        values: FieldValues,
    ) -> Result<(), OrmError> {
        WriteExecutor::write(environment, &self.model, &self.ids, values).await
    }

    pub async fn copy(
        &self,
        environment: &mut Environment,
        default: &FieldValues,
    ) -> Result<Self, OrmError> {
        let ids = CopyExecutor::copy(environment, &self.model, &self.ids, default).await?;
        Ok(Self::new(&self.model, ids))
    }

    pub async fn unlink(&self, environment: &mut Environment) -> Result<(), OrmError> {
        UnlinkExecutor::unlink(environment, &self.model, &self.ids).await
    }

    pub async fn call(
        &self,
        environment: &mut Environment,
        method: &str,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        let chain = environment.registry().method(&self.model, method)?.clone();
        if let Some(operation) = chain.operation() {
            environment
                .ensure_operation(&self.model, &operation, &self.ids)
                .await?;
        }
        NextMethod::entry(chain)
            .call(environment, self.clone(), arguments)
            .await
    }

    pub async fn export(
        &self,
        environment: &mut Environment,
        fields: &[&str],
    ) -> Result<Vec<FieldValues>, OrmError> {
        environment
            .ensure_operation(&self.model, &Operation::Export, &self.ids)
            .await?;
        self.read(environment, fields).await
    }
}
