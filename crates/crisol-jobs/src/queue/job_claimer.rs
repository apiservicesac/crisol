use std::time::Duration;

use crisol_core::{FieldKind, Value};
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, ModelSchema};
use sqlx::Row;

use crate::{ClaimedJob, Cron, Job, JobState, JobsError};

pub struct JobClaimer;

impl JobClaimer {
    pub async fn claim(
        environment: &mut Environment,
        worker: &str,
        lease: Duration,
    ) -> Result<Option<ClaimedJob>, JobsError> {
        let mut parameters = SqlParameters::new();
        let pending = parameters.push_text(JobState::Pending.code());
        let running = parameters.push_text(JobState::Running.code());
        let worker = parameters.push_text(worker);
        let lease = parameters.push_value(&FieldKind::Float, &Value::Float(lease.as_secs_f64()))?;
        let job_table = SqlIdentifier::quote(Job::TABLE)?;
        let cron_table = SqlIdentifier::quote(Cron::TABLE)?;
        let [
            state_column,
            attempts_column,
            date_started_column,
            date_done_column,
            worker_column,
            write_date_column,
            lease_expiration_date_column,
            id_column,
            date_scheduled_column,
            priority_column,
            name_column,
            handler_column,
            arguments_column,
            max_attempts_column,
            cron_id_column,
            user_id_column,
            lastcall_column,
        ] = SqlIdentifier::quote_all([
            Job::FIELD_STATE,
            Job::FIELD_ATTEMPTS,
            Job::FIELD_DATE_STARTED,
            Job::FIELD_DATE_DONE,
            Job::FIELD_WORKER,
            ModelSchema::WRITE_DATE,
            Job::FIELD_LEASE_EXPIRATION_DATE,
            ModelSchema::ID,
            Job::FIELD_DATE_SCHEDULED,
            Job::FIELD_PRIORITY,
            Job::FIELD_NAME,
            Job::FIELD_HANDLER,
            Job::FIELD_ARGUMENTS,
            Job::FIELD_MAX_ATTEMPTS,
            Job::FIELD_CRON_ID,
            Job::USER_ID,
            Cron::FIELD_LASTCALL,
        ])?;
        let sql = format!(
            "UPDATE {job_table} AS job SET {state_column} = {running}, \
                 {attempts_column} = job.{attempts_column} + 1, {date_started_column} = clock_timestamp(), \
                 {date_done_column} = NULL, {worker_column} = {worker}, {write_date_column} = now(), \
                 {lease_expiration_date_column} = clock_timestamp() + make_interval(secs => {lease}) \
             WHERE job.{id_column} = ( \
                 SELECT {id_column} FROM {job_table} \
                 WHERE {state_column} = {pending} AND {date_scheduled_column} <= clock_timestamp() \
                 ORDER BY {priority_column}, {date_scheduled_column}, {id_column} \
                 LIMIT 1 FOR UPDATE SKIP LOCKED) \
             RETURNING job.{id_column}, job.{name_column}, job.{handler_column}, job.{arguments_column}, \
                 job.{attempts_column}, job.{max_attempts_column}, job.{cron_id_column}, job.{user_id_column}, \
                 (SELECT {lastcall_column} FROM {cron_table} WHERE {cron_table}.{id_column} = job.{cron_id_column})"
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
