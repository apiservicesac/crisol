use crisol_hooks::JobHandlers;
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, ModelSchema};

use crate::{Job, JobState, JobsError, NewJob};

pub struct JobQueue;

impl JobQueue {
    pub async fn enqueue(environment: &mut Environment, job: NewJob) -> Result<i64, JobsError> {
        if JobHandlers::find(environment.registry(), &job.handler).is_none() {
            return Err(JobsError::UnknownHandler(job.handler));
        }
        let mut values = job.values();
        if job.user_id.is_none()
            && let Some(user_id) = environment.context().user_id()
        {
            values = values.with(Job::USER_ID, user_id);
        }
        let created = environment
            .as_superuser(async |environment| environment.create(Job::NAME, vec![values]).await)
            .await;
        created?
            .ids()
            .first()
            .copied()
            .ok_or_else(|| JobsError::Internal("the job was not created".to_owned()))
    }

    pub async fn cancel(environment: &mut Environment, ids: &[i64]) -> Result<u64, JobsError> {
        let mut parameters = SqlParameters::new();
        let cancelled = parameters.push_text(JobState::Cancelled.code());
        let pending = parameters.push_text(JobState::Pending.code());
        let ids = parameters.push_ids(ids);
        let job_table = SqlIdentifier::quote(Job::TABLE)?;
        let [state_column, date_done_column, write_date_column, id_column] =
            SqlIdentifier::quote_all([
                Job::FIELD_STATE,
                Job::FIELD_DATE_DONE,
                ModelSchema::WRITE_DATE,
                ModelSchema::ID,
            ])?;
        let sql = format!(
            "UPDATE {job_table} SET {state_column} = {cancelled}, {date_done_column} = clock_timestamp(), \
                 {write_date_column} = now() \
             WHERE {id_column} = ANY({ids}) AND {state_column} = {pending}"
        );
        Ok(environment
            .execute(SqlStatement::new(sql, parameters))
            .await?)
    }

    pub async fn requeue(environment: &mut Environment, ids: &[i64]) -> Result<u64, JobsError> {
        let mut parameters = SqlParameters::new();
        let pending = parameters.push_text(JobState::Pending.code());
        let failed = parameters.push_text(JobState::Failed.code());
        let cancelled = parameters.push_text(JobState::Cancelled.code());
        let ids = parameters.push_ids(ids);
        let job_table = SqlIdentifier::quote(Job::TABLE)?;
        let [
            state_column,
            attempts_column,
            date_scheduled_column,
            date_started_column,
            date_done_column,
            error_column,
            write_date_column,
            id_column,
        ] = SqlIdentifier::quote_all([
            Job::FIELD_STATE,
            Job::FIELD_ATTEMPTS,
            Job::FIELD_DATE_SCHEDULED,
            Job::FIELD_DATE_STARTED,
            Job::FIELD_DATE_DONE,
            Job::FIELD_ERROR,
            ModelSchema::WRITE_DATE,
            ModelSchema::ID,
        ])?;
        let sql = format!(
            "UPDATE {job_table} SET {state_column} = {pending}, {attempts_column} = 0, \
                 {date_scheduled_column} = clock_timestamp(), {date_started_column} = NULL, \
                 {date_done_column} = NULL, {error_column} = NULL, {write_date_column} = now() \
             WHERE {id_column} = ANY({ids}) AND {state_column} IN ({failed}, {cancelled})"
        );
        Ok(environment
            .execute(SqlStatement::new(sql, parameters))
            .await?)
    }
}
