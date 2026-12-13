use crisol_core::BoxFuture;
use crisol_orm::sql::SqlFragment;
use crisol_orm::{Environment, Operation};

use crate::{PermissionPolicy, SecurityError};

pub trait RuleExtension: Send + Sync {
    fn model(&self) -> &str;

    fn predicate<'a>(
        &'a self,
        policy: &'a PermissionPolicy,
        environment: &'a mut Environment,
        operation: &'a Operation,
        depth: usize,
    ) -> BoxFuture<'a, Result<SqlFragment, SecurityError>>;
}
