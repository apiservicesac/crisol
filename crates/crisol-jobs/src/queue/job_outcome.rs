use crisol_core::{FieldKind, Value};
use crisol_orm::Environment;
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use sqlx::Row;

use crate::{ClaimedJob, CronOutcome, Job, JobFailure, JobState, JobsError, RetryBackoff};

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
        let done = parameters.push_text(JobState::Done.as_str());
        let fence = Self::fence(&mut parameters, job)?;
        let job_table = SqlIdentifier::quote(Job::TABLE)?;
        let sql = format!(
            "UPDATE {job_table} SET \"state\" = {done}, \"date_done\" = clock_timestamp(), \
                 \"error\" = NULL, \"lease_expiration_date\" = NULL, \"write_date\" = now() \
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
        let pending = parameters.push_text(JobState::Pending.as_str());
        let failed = parameters.push_text(JobState::Failed.as_str());
        let error = parameters.push_text(&failure.to_string());
        let delay = parameters.push_value(
            &FieldKind::Float,
            &Value::Float(RetryBackoff::delay(job.attempt).as_secs_f64()),
        )?;
        let fence = Self::fence(&mut parameters, job)?;
        let job_table = SqlIdentifier::quote(Job::TABLE)?;
        let sql = format!(
            "UPDATE {job_table} SET \
                 \"state\" = CASE WHEN \"attempts\" >= \"max_attempts\" THEN {failed} ELSE {pending} END, \
                 \"date_scheduled\" = CASE WHEN \"attempts\" >= \"max_attempts\" THEN \"date_scheduled\" \
                     ELSE clock_timestamp() + make_interval(secs => {delay}) END, \
                 \"date_done\" = CASE WHEN \"attempts\" >= \"max_attempts\" THEN clock_timestamp() END, \
                 \"error\" = {error}, \"lease_expiration_date\" = NULL, \"write_date\" = now() \
             WHERE {fence} \
             RETURNING \"state\""
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let Some(row) = rows.first() else {
            return Ok(JobState::Running);
        };
        let state = if row.try_get::<String, _>(0)? == JobState::Failed.as_str() {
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
        let running = parameters.push_text(JobState::Running.as_str());
        let attempt = parameters.push_value(&FieldKind::Integer, &Value::Integer(job.attempt))?;
        Ok(format!(
            "\"id\" = {id} AND \"state\" = {running} AND \"attempts\" = {attempt}"
        ))
    }
}
