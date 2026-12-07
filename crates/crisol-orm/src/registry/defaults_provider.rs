use crisol_core::{BoxFuture, FieldValues};

use crate::{Environment, OrmError};

/// Supplies default values stored as data, such as Odoo's `ir.default`.
/// Called once per create call and model, before field defaults; values the
/// caller passes always win. Registered with `RegistryBuilder::defaults_provider`.
pub trait DefaultsProvider: Send + Sync {
    fn defaults<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
    ) -> BoxFuture<'a, Result<FieldValues, OrmError>>;
}
