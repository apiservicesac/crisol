use crisol_core::BoxFuture;
use crisol_orm::sql::SqlStatement;
use crisol_orm::{Environment, JobHandler, JobRun, OrmError};

/// `base.user_log_gc`: keeps the last login of each user (Odoo's
/// `_gc_user_logs`).
pub struct UserLogCleanup;

impl UserLogCleanup {
    pub const NAME: &'static str = "base.user_log_gc";

    async fn clean(environment: &mut Environment) -> Result<(), OrmError> {
        environment
            .execute(SqlStatement::without_parameters(
                "DELETE FROM \"res_users_log\" AS \"older\" WHERE EXISTS ( \
                     SELECT 1 FROM \"res_users_log\" AS \"newer\" \
                     WHERE \"newer\".\"create_uid\" = \"older\".\"create_uid\" \
                       AND \"newer\".\"create_date\" > \"older\".\"create_date\")"
                    .to_owned(),
            ))
            .await?;
        Ok(())
    }
}

impl JobHandler for UserLogCleanup {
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
