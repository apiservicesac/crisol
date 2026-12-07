use std::time::Duration;

use crisol_core::{FieldKind, Value};
use crisol_orm::Environment;
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use sqlx::Row;

use crate::{ClaimedJob, Cron, Job, JobState, JobsError};

/// Takes the next pending job whose date has come, most urgent first. The
/// row is chosen with `FOR UPDATE SKIP LOCKED`, so workers claiming at the
/// same time never take the same job, and marked `running` with a lease;
/// the caller commits the claim before running the job, so the queue
/// shows it running.
pub struct JobClaimer;

impl JobClaimer {
    pub async fn claim(
        environment: &mut Environment,
        worker: &str,
        lease: Duration,
    ) -> Result<Option<ClaimedJob>, JobsError> {
        let mut parameters = SqlParameters::new();
        let pending = parameters.push_text(JobState::Pending.as_str());
        let running = parameters.push_text(JobState::Running.as_str());
        let worker = parameters.push_text(worker);
        let lease = parameters.push_value(&FieldKind::Float, &Value::Float(lease.as_secs_f64()))?;
        let job_table = SqlIdentifier::quote(Job::TABLE)?;
        let cron_table = SqlIdentifier::quote(Cron::TABLE)?;
        let sql = format!(
            "UPDATE {job_table} AS \"job\" SET \"state\" = {running}, \
                 \"attempts\" = \"job\".\"attempts\" + 1, \"date_started\" = clock_timestamp(), \
                 \"date_done\" = NULL, \"worker\" = {worker}, \"write_date\" = now(), \
                 \"lease_expiration_date\" = clock_timestamp() + make_interval(secs => {lease}) \
             WHERE \"job\".\"id\" = ( \
                 SELECT \"id\" FROM {job_table} \
                 WHERE \"state\" = {pending} AND \"date_scheduled\" <= clock_timestamp() \
                 ORDER BY \"priority\", \"date_scheduled\", \"id\" \
                 LIMIT 1 FOR UPDATE SKIP LOCKED) \
             RETURNING \"job\".\"id\", \"job\".\"name\", \"job\".\"handler\", \"job\".\"arguments\", \
                 \"job\".\"attempts\", \"job\".\"max_attempts\", \"job\".\"cron_id\", \"job\".\"user_id\", \
                 (SELECT \"lastcall\" FROM {cron_table} WHERE {cron_table}.\"id\" = \"job\".\"cron_id\")"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let Some(row) = rows.first() else {
            return Ok(None);
        };
        Ok(Some(ClaimedJob {
            id: row.try_get(0)?,
            name: row.try_get(1)?,
            handler: row.try_get(2)?,
            arguments: row
                .try_get::<Option<serde_json::Value>, _>(3)?
                .unwrap_or_else(|| serde_json::Value::Object(serde_json::Map::new())),
            attempt: row.try_get(4)?,
            max_attempts: row.try_get(5)?,
            cron_id: row.try_get(6)?,
            user_id: row.try_get(7)?,
            last_call: row.try_get(8)?,
        }))
    }
}
