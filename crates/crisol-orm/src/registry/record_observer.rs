use crisol_core::{BoxFuture, FieldValues};

use super::ModelSchema;
use crate::{Environment, OrmError};

/// Told about the records of the models it observes as they are created,
/// written and deleted through the ORM's public API, after the access
/// checks, in the caller's environment (Odoo's overrides of `create`,
/// `write` and `unlink` in a mixin). `mail` uses it for `mail.thread`:
/// tracking values, followers and the clean-up of messages.
pub trait RecordObserver: Send + Sync {
    /// Whether it observes the records of this model.
    fn observes(&self, schema: &ModelSchema) -> bool;

    /// The fields whose values before a write `written` receives.
    fn previous_fields(&self, schema: &ModelSchema) -> Vec<String>;

    /// After records were created.
    fn created<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
    ) -> BoxFuture<'a, Result<(), OrmError>>;

    /// After records were written: `previous` holds each record's `id` and
    /// its values of `previous_fields` that the write gave, read before it.
    fn written<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        previous: &'a [FieldValues],
        values: &'a FieldValues,
    ) -> BoxFuture<'a, Result<(), OrmError>>;

    /// Before records are deleted.
    fn unlinking<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
    ) -> BoxFuture<'a, Result<(), OrmError>>;
}
