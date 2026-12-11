use crisol_core::BoxFuture;

use crate::{Environment, NextMethod, OrmError, RecordSet};

pub trait MethodHandler: Send + Sync {
    fn call<'a>(
        &'a self,
        environment: &'a mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
        next: NextMethod,
    ) -> BoxFuture<'a, Result<serde_json::Value, OrmError>>;
}
