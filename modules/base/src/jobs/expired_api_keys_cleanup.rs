use crisol_core::BoxFuture;
use crisol_orm::sql::SqlStatement;
use crisol_orm::{Environment, JobHandler, JobRun, OrmError};

/// `base.api_key_gc`: deletes the API keys past their expiration date
/// (Odoo's `_gc_user_apikeys`).
pub struct ExpiredApiKeysCleanup;

impl ExpiredApiKeysCleanup {
    pub const NAME: &'static str = "base.api_key_gc";

    async fn clean(environment: &mut Environment) -> Result<(), OrmError> {
        environment
            .execute(SqlStatement::without_parameters(
                "DELETE FROM \"res_users_apikeys\" \
                 WHERE \"expiration_date\" IS NOT NULL AND \"expiration_date\" < now()"
                    .to_owned(),
            ))
            .await?;
        Ok(())
    }
}

impl JobHandler for ExpiredApiKeysCleanup {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        job: &'a JobRun,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = job;
        Box::pin(Self::clean(environment))
    }

    fn autovacuum(&self) -> bool {
        true
    }
}
