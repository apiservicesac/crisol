use std::sync::Arc;

use crisol_core::BoxFuture;

use super::{AccessRule, FieldAccess, Operation};
use crate::{Environment, OrmError};

pub trait AccessPolicy: Send + Sync {
    fn user_id(&self) -> i64;

    fn rule<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        operation: &'a Operation,
    ) -> BoxFuture<'a, Result<Arc<AccessRule>, OrmError>>;

    fn field_access<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
    ) -> BoxFuture<'a, Result<Arc<FieldAccess>, OrmError>>;

    fn records_changed<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
    ) -> BoxFuture<'a, Result<(), OrmError>>;
}
