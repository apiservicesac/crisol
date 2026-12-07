use crisol_core::BoxFuture;
use crisol_orm::sql::{SqlIdentifier, SqlStatement};
use crisol_orm::{ChangeObserver, Environment, OrmError};

use crate::models::{FieldPermission, Grant, Group, PermissionState, User};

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
            let state_table = SqlIdentifier::quote(PermissionState::TABLE)?;
            environment
                .execute(SqlStatement::without_parameters(format!(
                    "UPDATE {state_table} SET \"generation\" = \"generation\" + 1"
                )))
                .await?;
            Ok(())
        })
    }
}
