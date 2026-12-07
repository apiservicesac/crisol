use crisol_core::BoxFuture;
use crisol_jobs::{Cron, CronTrigger};
use crisol_orm::sql::{SqlIdentifier, SqlStatement};
use crisol_orm::{Environment, JobHandler, JobRun, OrmError};

/// `base.cron_trigger_gc`: deletes the triggers of inactive scheduled
/// actions older than a week; active ones lose theirs when they run (Odoo's
/// `_gc_cron_triggers`).
pub struct CronTriggerCleanup;

impl CronTriggerCleanup {
    pub const NAME: &'static str = "base.cron_trigger_gc";

    async fn clean(environment: &mut Environment) -> Result<(), OrmError> {
        let trigger_table = SqlIdentifier::quote(CronTrigger::TABLE)?;
        let cron_table = SqlIdentifier::quote(Cron::TABLE)?;
        environment
            .execute(SqlStatement::without_parameters(format!(
                "DELETE FROM {trigger_table} AS \"trigger\" USING {cron_table} AS \"cron\" \
                 WHERE \"trigger\".\"cron_id\" = \"cron\".\"id\" AND NOT \"cron\".\"active\" \
                   AND \"trigger\".\"call_at\" < now() - interval '1 week'"
            )))
            .await?;
        Ok(())
    }
}

impl JobHandler for CronTriggerCleanup {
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
