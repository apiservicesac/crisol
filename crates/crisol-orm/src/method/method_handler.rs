use crisol_core::BoxFuture;

use crate::{Environment, NextMethod, OrmError, RecordSet};

/// One implementation of a model method. The original definition and every
/// override implement this trait; `next` is Odoo's `super()`.
pub trait MethodHandler: Send + Sync {
    fn call<'a>(
        &'a self,
        environment: &'a mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
        next: NextMethod,
    ) -> BoxFuture<'a, Result<serde_json::Value, OrmError>>;
}
