use std::sync::Arc;

use crisol_core::BoxFuture;

use super::{AccessRule, FieldAccess};
use crate::{Environment, OrmError};

/// Decides what the user of an environment may do. The ORM asks it before
/// every search, read, write, create, unlink and method call made through
/// its public API; an environment without a policy (or inside `as_superuser`)
/// acts as the superuser. `crisol-security` implements it.
pub trait AccessPolicy: Send + Sync {
    /// The user the policy decides for.
    fn user_id(&self) -> i64;

    /// The rule of one operation on one model.
    fn rule<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        operation: &'a str,
    ) -> BoxFuture<'a, Result<Arc<AccessRule>, OrmError>>;

    /// Hidden and read-only fields of a model.
    fn field_access<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
    ) -> BoxFuture<'a, Result<Arc<FieldAccess>, OrmError>>;

    /// Told after records of `model` are created, written or deleted (in
    /// sudo too), so changes to permissions take effect at once.
    fn records_changed<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
    ) -> BoxFuture<'a, Result<(), OrmError>>;
}
