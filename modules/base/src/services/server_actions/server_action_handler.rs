use crisol_core::{BoxFuture, FieldValues};
use crisol_orm::{Environment, OrmError};
use serde_json::Value as Json;

pub trait ServerActionHandler: Send + Sync {
    fn state(&self) -> &'static str;

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        action: &'a FieldValues,
        model: &'a str,
        ids: &'a [i64],
    ) -> BoxFuture<'a, Result<Option<Json>, OrmError>>;
}
