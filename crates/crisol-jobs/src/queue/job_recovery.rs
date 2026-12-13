use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, ModelSchema};
use sqlx::Row;

use crate::{CronOutcome, Job, JobState, JobsError};

pub struct JobRecovery;

impl JobRecovery {
    pub const MESSAGE: &'static str = "The worker running the job stopped before it finished.";

    pub async fn recover(environment: &mut Environment) -> Result<Vec<i64>, JobsError> {
        let mut parameters = SqlParameters::new();
        let running = parameters.push_text(JobState::Running.code());
        let pending = parameters.push_text(JobState::Pending.code());
        let failed = parameters.push_text(JobState::Failed.code());
        let message = parameters.push_text(Self::MESSAGE);
        let job_table = SqlIdentifier::quote(Job::TABLE)?;
        let [
            state_column,
            attempts_column,
            max_attempts_column,
            date_done_column,
            error_column,
            lease_expiration_date_column,
            write_date_column,
            id_column,
            cron_id_column,
        ] = SqlIdentifier::quote_all([
            Job::FIELD_STATE,
            Job::FIELD_ATTEMPTS,
            Job::FIELD_MAX_ATTEMPTS,
            Job::FIELD_DATE_DONE,
            Job::FIELD_ERROR,
            Job::FIELD_LEASE_EXPIRATION_DATE,
            ModelSchema::WRITE_DATE,
            ModelSchema::ID,
            Job::FIELD_CRON_ID,
        ])?;
        let sql = format!(
            "UPDATE {job_table} SET \
                 {state_column} = CASE WHEN {attempts_column} >= {max_attempts_column} THEN {failed} ELSE {pending} END, \
                 {date_done_column} = CASE WHEN {attempts_column} >= {max_attempts_column} THEN clock_timestamp() END, \
                 {error_column} = {message}, {lease_expiration_date_column} = NULL, {write_date_column} = now() \
             WHERE {id_column} IN ( \
                 SELECT {id_column} FROM {job_table} \
                 WHERE {state_column} = {running} AND {lease_expiration_date_column} < clock_timestamp() \
                 FOR UPDATE SKIP LOCKED) \
             RETURNING {id_column}, {state_column}, {cron_id_column}"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let mut recovered = Vec::with_capacity(rows.len());
        for row in rows {
            let id: i64 = row.try_get(0)?;
            let state: String = row.try_get(1)?;
            let cron_id: Option<i64> = row.try_get(2)?;
            if state == JobState::Failed.code()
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
