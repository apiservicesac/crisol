use crisol_hooks::JobHandlers;
use crisol_orm::Environment;
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};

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
            values = values.with("user_id", user_id);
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
        let sql = format!(
            "UPDATE {job_table} SET \"state\" = {cancelled}, \"date_done\" = clock_timestamp(), \
                 \"write_date\" = now() \
             WHERE \"id\" = ANY({ids}) AND \"state\" = {pending}"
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
        let sql = format!(
            "UPDATE {job_table} SET \"state\" = {pending}, \"attempts\" = 0, \
                 \"date_scheduled\" = clock_timestamp(), \"date_started\" = NULL, \
                 \"date_done\" = NULL, \"error\" = NULL, \"write_date\" = now() \
             WHERE \"id\" = ANY({ids}) AND \"state\" IN ({failed}, {cancelled})"
        );
        Ok(environment
            .execute(SqlStatement::new(sql, parameters))
            .await?)
    }
}
