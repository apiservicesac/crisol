use crisol_core::{BoxFuture, FieldValues};
use crisol_orm::{Environment, ModelSchema, OrmError, RecordObserver};
use serde_json::Value as Json;

use super::AuditTrail;

/// Keeps `audit.log` for every change, whatever makes it (the API, a
/// method call, a job, another module): created, written and deleted
/// records, and the calls of methods that change data. Entries of
/// models declared `unaudited` (the audit log itself, messages, sessions)
/// are left out, and so are the records modules install.
pub struct AuditObserver;

impl RecordObserver for AuditObserver {
    fn observes(&self, schema: &ModelSchema) -> bool {
        schema.audited
    }

    /// Every field: a write reads the previous values of the ones it changes.
    fn previous_fields(&self, schema: &ModelSchema) -> Vec<String> {
        schema
            .fields()
            .iter()
            .map(|field| field.name.clone())
            .collect()
    }

    fn created<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
        values: &'a [FieldValues],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            if environment.installing() {
                return Ok(());
            }
            AuditTrail::record(
                environment,
                model,
                ids,
                AuditTrail::CREATE,
                None,
                AuditTrail::created_values(values),
            )
            .await
        })
    }

    fn written<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        previous: &'a [FieldValues],
        values: &'a FieldValues,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(AuditTrail::record_changes(
            environment,
            model,
            previous,
            values,
        ))
    }

    fn unlinking<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            if environment.installing() {
                return Ok(());
            }
            AuditTrail::record(
                environment,
                model,
                ids,
                AuditTrail::UNLINK,
                None,
                Json::Null,
            )
            .await
        })
    }

    fn called<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
        method: &'a str,
        arguments: &'a Json,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            if environment.installing() {
                return Ok(());
            }
            AuditTrail::record(
                environment,
                model,
                ids,
                AuditTrail::CALL,
                Some(method),
                arguments.clone(),
            )
            .await
        })
    }
}
