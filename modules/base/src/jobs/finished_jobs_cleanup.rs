use crisol_core::{BoxFuture, FieldKind, Value};
use crisol_jobs::{Job, JobState};
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, JobHandler, JobRun, OrmError};

/// `base.job_gc`: deletes the jobs done or cancelled more than
/// `RETENTION_DAYS` ago; failed jobs stay until someone looks at them.
pub struct FinishedJobsCleanup;

impl FinishedJobsCleanup {
    pub const NAME: &'static str = "base.job_gc";
    pub const RETENTION_DAYS: i64 = 30;

    async fn clean(environment: &mut Environment) -> Result<(), OrmError> {
        let mut parameters = SqlParameters::new();
        let done = parameters.push_text(JobState::Done.as_str());
        let cancelled = parameters.push_text(JobState::Cancelled.as_str());
        let days =
            parameters.push_value(&FieldKind::Integer, &Value::Integer(Self::RETENTION_DAYS))?;
        let job_table = SqlIdentifier::quote(Job::TABLE)?;
        let sql = format!(
            "DELETE FROM {job_table} WHERE \"state\" IN ({done}, {cancelled}) \
             AND \"write_date\" < now() - make_interval(days => {days}::int)"
        );
        environment
            .execute(SqlStatement::new(sql, parameters))
            .await?;
        Ok(())
    }
}

impl JobHandler for FinishedJobsCleanup {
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
