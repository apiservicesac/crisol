use crisol_core::BoxFuture;
use crisol_loader::ReflectedField;
use crisol_orm::sql::{SqlIdentifier, SqlStatement};
use crisol_orm::{ChangeObserver, Environment, OrmError};
use crisol_security::FieldPermission;

pub struct FieldAccessLink;

impl FieldAccessLink {
    pub const WATCHED_MODELS: [&'static str; 1] = [FieldPermission::NAME];
}

impl ChangeObserver for FieldAccessLink {
    fn models(&self) -> &[&'static str] {
        &Self::WATCHED_MODELS
    }

    fn changed<'a>(
        &'a self,
        environment: &'a mut Environment,
        _model: &'a str,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            let access_table = SqlIdentifier::quote(FieldPermission::TABLE)?;
            let fields_table = SqlIdentifier::quote(ReflectedField::TABLE)?;
            environment
                .execute(SqlStatement::without_parameters(format!(
                    "UPDATE {access_table} AS \"access\" \
                     SET \"field_id\" = \"fields\".\"id\" \
                     FROM {fields_table} AS \"fields\" \
                     WHERE \"fields\".\"model\" = \"access\".\"model\" \
                     AND \"fields\".\"name\" = \"access\".\"field\" \
                     AND \"access\".\"field_id\" IS DISTINCT FROM \"fields\".\"id\""
                )))
                .await?;
            Ok(())
        })
    }
}
