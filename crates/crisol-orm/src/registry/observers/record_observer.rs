use crisol_core::{BoxFuture, FieldValues};

use crate::registry::ModelSchema;
use crate::{Environment, OrmError};

pub trait RecordObserver: Send + Sync {
    fn observes(&self, schema: &ModelSchema) -> bool;

    fn previous_fields(&self, schema: &ModelSchema) -> Vec<String>;

    fn created<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
        values: &'a [FieldValues],
    ) -> BoxFuture<'a, Result<(), OrmError>>;

    fn written<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        previous: &'a [FieldValues],
        values: &'a FieldValues,
    ) -> BoxFuture<'a, Result<(), OrmError>>;

    fn unlinking<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
    ) -> BoxFuture<'a, Result<(), OrmError>>;
}
