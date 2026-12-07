use crisol_core::BoxFuture;
use crisol_orm::sql::SqlStatement;
use crisol_orm::{ChangeObserver, Environment, OrmError};

use crate::models::{FieldPermission, Grant, Group, User};

/// Grows the generation of `crisol.permission.state` with every change of
/// groups, users, permissions or field access, in the same
/// transaction, so every process drops the rules it compiled before.
pub struct PermissionGeneration;

impl PermissionGeneration {
    pub const WATCHED_MODELS: [&'static str; 4] =
        [Group::NAME, User::NAME, Grant::NAME, FieldPermission::NAME];
}

impl ChangeObserver for PermissionGeneration {
    fn models(&self) -> &[&'static str] {
        &Self::WATCHED_MODELS
    }

    fn changed<'a>(
        &'a self,
        environment: &'a mut Environment,
        _model: &'a str,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            environment
                .execute(SqlStatement::without_parameters(
                    "UPDATE \"crisol_permission_state\" SET \"generation\" = \"generation\" + 1"
                        .to_owned(),
                ))
                .await?;
            Ok(())
        })
    }
}
