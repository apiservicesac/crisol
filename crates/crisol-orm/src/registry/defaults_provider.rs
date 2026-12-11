use crisol_core::{BoxFuture, FieldValues};

use crate::{Environment, OrmError};

pub trait DefaultsProvider: Send + Sync {
    fn defaults<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
    ) -> BoxFuture<'a, Result<FieldValues, OrmError>>;
}
