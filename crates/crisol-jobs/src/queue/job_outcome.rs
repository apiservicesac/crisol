use crisol_core::{FieldKind, Value};
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, ModelSchema};
use sqlx::Row;

use crate::{ClaimedJob, CronOutcome, Job, JobFailure, JobState, JobsError, RetryPolicy};

pub struct JobOutcome;

impl JobOutcome {
    // Held for the whole run: recovery skips locked rows, so it only takes back jobs of dead workers.
    pub async fn lock(environment: &mut Environment, job: &ClaimedJob) -> Result<bool, JobsError> {
        let mut parameters = SqlParameters::new();
        let fence = Self::fence(&mut parameters, job)?;
        let job_table = SqlIdentifier::quote(Job::TABLE)?;
        let sql = format!("SELECT 1 FROM {job_table} WHERE {fence} FOR UPDATE");
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        Ok(!rows.is_empty())
    }

    pub(crate) async fn succeed(
        environment: &mut Environment,
        job: &ClaimedJob,
    ) -> Result<(), JobsError> {
        let mut parameters = SqlParameters::new();
        let done = parameters.push_text(JobState::Done.code());
        let fence = Self::fence(&mut parameters, job)?;
        let job_table = SqlIdentifier::quote(Job::TABLE)?;
        let [
            state_column,
            date_done_column,
            error_column,
            lease_expiration_date_column,
            write_date_column,
        ] = SqlIdentifier::quote_all([
            Job::FIELD_STATE,
            Job::FIELD_DATE_DONE,
            Job::FIELD_ERROR,
            Job::FIELD_LEASE_EXPIRATION_DATE,
            ModelSchema::WRITE_DATE,
        ])?;
        let sql = format!(
            "UPDATE {job_table} SET {state_column} = {done}, {date_done_column} = clock_timestamp(), \
                 {error_column} = NULL, {lease_expiration_date_column} = NULL, {write_date_column} = now() \
             WHERE {fence}"
        );
        environment
            .execute(SqlStatement::new(sql, parameters))
            .await?;
        if let Some(cron_id) = job.cron_id {
            CronOutcome::succeeded(environment, cron_id).await?;
        }
        Ok(())
    }

    pub async fn fail(
        environment: &mut Environment,
        job: &ClaimedJob,
        failure: &JobFailure,
    ) -> Result<JobState, JobsError> {
        let mut parameters = SqlParameters::new();
        let pending = parameters.push_text(JobState::Pending.code());
        let failed = parameters.push_text(JobState::Failed.code());
        let error = parameters.push_text(&failure.to_string());
        let delay = parameters.push_value(
            &FieldKind::Float,
            &Value::Float(RetryPolicy::JOBS.delay(job.attempt).as_secs_f64()),
        )?;
        let fence = Self::fence(&mut parameters, job)?;
        let job_table = SqlIdentifier::quote(Job::TABLE)?;
        let [
            state_column,
            attempts_column,
            max_attempts_column,
            date_scheduled_column,
            date_done_column,
            error_column,
            lease_expiration_date_column,
            write_date_column,
        ] = SqlIdentifier::quote_all([
            Job::FIELD_STATE,
            Job::FIELD_ATTEMPTS,
            Job::FIELD_MAX_ATTEMPTS,
            Job::FIELD_DATE_SCHEDULED,
            Job::FIELD_DATE_DONE,
            Job::FIELD_ERROR,
            Job::FIELD_LEASE_EXPIRATION_DATE,
            ModelSchema::WRITE_DATE,
        ])?;
        let sql = format!(
            "UPDATE {job_table} SET \
                 {state_column} = CASE WHEN {attempts_column} >= {max_attempts_column} THEN {failed} ELSE {pending} END, \
                 {date_scheduled_column} = CASE WHEN {attempts_column} >= {max_attempts_column} THEN {date_scheduled_column} \
                     ELSE clock_timestamp() + make_interval(secs => {delay}) END, \
                 {date_done_column} = CASE WHEN {attempts_column} >= {max_attempts_column} THEN clock_timestamp() END, \
                 {error_column} = {error}, {lease_expiration_date_column} = NULL, {write_date_column} = now() \
             WHERE {fence} \
             RETURNING {state_column}"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let Some(row) = rows.first() else {
            return Ok(JobState::Running);
        };
        let state = if row.try_get::<String, _>(0)? == JobState::Failed.code() {
            JobState::Failed
        } else {
            JobState::Pending
        };
        if state == JobState::Failed
            && let Some(cron_id) = job.cron_id
        {
            CronOutcome::failed(environment, cron_id).await?;
        }
        Ok(state)
    }

    fn fence(parameters: &mut SqlParameters, job: &ClaimedJob) -> Result<String, JobsError> {
        let id = parameters.push_value(&FieldKind::Integer, &Value::Integer(job.id))?;
        let running = parameters.push_text(JobState::Running.code());
        let attempt = parameters.push_value(&FieldKind::Integer, &Value::Integer(job.attempt))?;
        let [id_column, state_column, attempts_column] =
            SqlIdentifier::quote_all([ModelSchema::ID, Job::FIELD_STATE, Job::FIELD_ATTEMPTS])?;
        Ok(format!(
            "{id_column} = {id} AND {state_column} = {running} AND {attempts_column} = {attempt}"
        ))
    }
}
