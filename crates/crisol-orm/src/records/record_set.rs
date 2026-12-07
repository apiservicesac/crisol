use crisol_core::{CrisolError, FieldValues, TypedModel};

use super::{ReadExecutor, UnlinkExecutor, WriteExecutor};
use crate::{Environment, MethodExposure, NextMethod, Operation, OrmError};

/// An ordered set of record ids of one model (Odoo's recordset).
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

    /// Reads the given fields (all fields when empty) in one query per table.
    pub async fn read(
        &self,
        environment: &mut Environment,
        field_names: &[&str],
    ) -> Result<Vec<FieldValues>, OrmError> {
        ReadExecutor::read(environment, &self.model, &self.ids, field_names).await
    }

    /// Reads the fields of `T` and converts each record into a `T`.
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

    /// Writes the same values on every record with one UPDATE.
    pub async fn write(
        &self,
        environment: &mut Environment,
        values: FieldValues,
    ) -> Result<(), OrmError> {
        WriteExecutor::write(environment, &self.model, &self.ids, values).await
    }

    pub async fn unlink(&self, environment: &mut Environment) -> Result<(), OrmError> {
        UnlinkExecutor::unlink(environment, &self.model, &self.ids).await
    }

    /// Calls a model method through its full inheritance chain. When access
    /// is enforced, the user needs the method's operation on every record:
    /// its named permission, or `read` / `write` after its exposure.
    pub async fn call(
        &self,
        environment: &mut Environment,
        method: &str,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        let chain = environment.registry().method(&self.model, method)?.clone();
        if let Some(operation) = chain.operation() {
            environment
                .ensure_operation(&self.model, operation, &self.ids)
                .await?;
        }
        let changes_data = chain.exposure == MethodExposure::Write;
        let answer = NextMethod::entry(chain)
            .call(environment, self.clone(), arguments.clone())
            .await?;
        if changes_data {
            let registry = environment.registry().clone();
            for observer in registry.record_observers(&self.model) {
                observer
                    .called(environment, &self.model, &self.ids, method, &arguments)
                    .await?;
            }
        }
        Ok(answer)
    }

    /// Reads records to export them (Odoo's `export_data`): the user needs
    /// `export` on every record besides `read`, and the export is told to
    /// the record observers as a call of `export` with the fields.
    pub async fn export(
        &self,
        environment: &mut Environment,
        fields: &[&str],
    ) -> Result<Vec<FieldValues>, OrmError> {
        environment
            .ensure_operation(&self.model, Operation::EXPORT, &self.ids)
            .await?;
        let records = self.read(environment, fields).await?;
        let arguments = serde_json::json!({ "fields": fields });
        let registry = environment.registry().clone();
        for observer in registry.record_observers(&self.model) {
            observer
                .called(
                    environment,
                    &self.model,
                    &self.ids,
                    Operation::EXPORT,
                    &arguments,
                )
                .await?;
        }
        Ok(records)
    }
}
