use crisol_core::BoxFuture;
use crisol_orm::sql::SqlStatement;
use crisol_orm::{ChangeObserver, Environment, OrmError};

/// Points every field access entry at its `ir.model.fields` record
/// (`field_id`) from its model and field names, in the same transaction as
/// any change, so a field's form lists its access entries. The names stay
/// what the permission engine reads.
pub struct FieldAccessLink;

impl FieldAccessLink {
    pub const WATCHED_MODELS: [&'static str; 1] = ["crisol.field.access"];
    pub const LINK: &'static str = "UPDATE \"crisol_field_access\" AS \"access\" \
         SET \"field_id\" = \"fields\".\"id\" \
         FROM \"ir_model_fields\" AS \"fields\" \
         WHERE \"fields\".\"model\" = \"access\".\"model\" \
         AND \"fields\".\"name\" = \"access\".\"field\" \
         AND \"access\".\"field_id\" IS DISTINCT FROM \"fields\".\"id\"";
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
            environment
                .execute(SqlStatement::without_parameters(Self::LINK.to_owned()))
                .await?;
            Ok(())
        })
    }
}
