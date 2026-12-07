use crisol_orm::Environment;
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use sqlx::Row;

use crate::{CronOutcome, Job, JobState, JobsError};

/// Takes back the jobs of workers that died: `running` jobs past their
/// lease whose row no transaction holds (a live worker keeps its job's row
/// locked while the handler runs). They are queued again, or fail when
/// that was their last attempt.
pub struct JobRecovery;

impl JobRecovery {
    pub const MESSAGE: &'static str = "The worker running the job stopped before it finished.";

    /// Returns the ids of the jobs taken back.
    pub async fn recover(environment: &mut Environment) -> Result<Vec<i64>, JobsError> {
        let mut parameters = SqlParameters::new();
        let running = parameters.push_text(JobState::Running.as_str());
        let pending = parameters.push_text(JobState::Pending.as_str());
        let failed = parameters.push_text(JobState::Failed.as_str());
        let message = parameters.push_text(Self::MESSAGE);
        let job_table = SqlIdentifier::quote(Job::TABLE)?;
        let sql = format!(
            "UPDATE {job_table} SET \
                 \"state\" = CASE WHEN \"attempts\" >= \"max_attempts\" THEN {failed} ELSE {pending} END, \
                 \"date_done\" = CASE WHEN \"attempts\" >= \"max_attempts\" THEN clock_timestamp() END, \
                 \"error\" = {message}, \"lease_expiration_date\" = NULL, \"write_date\" = now() \
             WHERE \"id\" IN ( \
                 SELECT \"id\" FROM {job_table} \
                 WHERE \"state\" = {running} AND \"lease_expiration_date\" < clock_timestamp() \
                 FOR UPDATE SKIP LOCKED) \
             RETURNING \"id\", \"state\", \"cron_id\""
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let mut recovered = Vec::with_capacity(rows.len());
        for row in rows {
            let id: i64 = row.try_get(0)?;
            let state: String = row.try_get(1)?;
            let cron_id: Option<i64> = row.try_get(2)?;
            if state == JobState::Failed.as_str()
                && let Some(cron_id) = cron_id
            {
                CronOutcome::failed(environment, cron_id).await?;
            }
            tracing::warn!(job_id = id, "{}", Self::MESSAGE);
            recovered.push(id);
        }
        Ok(recovered)
    }
}
