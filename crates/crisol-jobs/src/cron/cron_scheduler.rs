use chrono::{DateTime, Utc};
use crisol_core::typed::FieldReader;
use crisol_core::{CodeTerm, FieldKind, FieldValues, Value};
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement, TranslatedText};
use crisol_orm::{Environment, ModelSchema};
use sqlx::Row;

use crate::{
    Cron, CronInterval, CronTrigger, IntervalUnit, Job, JobQueue, JobState, JobsError, NewJob,
};

// SKIP LOCKED under REPEATABLE READ: two workers never queue the same call.
pub struct CronScheduler;

impl CronScheduler {
    pub const FIELDS: [&'static str; 8] = [
        Cron::FIELD_NAME,
        Cron::FIELD_HANDLER,
        Cron::FIELD_ARGUMENTS,
        Cron::FIELD_PRIORITY,
        Cron::USER_ID,
        Cron::FIELD_INTERVAL_NUMBER,
        Cron::FIELD_INTERVAL_TYPE,
        Cron::FIELD_NEXTCALL,
    ];
    pub(crate) const LOCK_NOT_AVAILABLE: &'static str = "55P03";
    pub const ALREADY_RUNNING: CodeTerm =
        CodeTerm::new("base", "This scheduled action is already running.", file!());
    pub const MESSAGES: [CodeTerm; 1] = [Self::ALREADY_RUNNING];

    pub async fn enqueue_due(environment: &mut Environment) -> Result<Vec<i64>, JobsError> {
        environment
            .execute(SqlStatement::without_parameters(
                "SET TRANSACTION ISOLATION LEVEL REPEATABLE READ".to_owned(),
            ))
            .await?;
        let mut parameters = SqlParameters::new();
        let pending = parameters.push_text(JobState::Pending.code());
        let running = parameters.push_text(JobState::Running.code());
        let trigger_table = SqlIdentifier::quote(CronTrigger::TABLE)?;
        let job_table = SqlIdentifier::quote(Job::TABLE)?;
        let cron_table = SqlIdentifier::quote(Cron::TABLE)?;
        let [
            id_column,
            active_column,
            nextcall_column,
            cron_id_column,
            call_at_column,
            state_column,
            failure_count_column,
            priority_column,
        ] = SqlIdentifier::quote_all([
            ModelSchema::ID,
            Cron::FIELD_ACTIVE,
            Cron::FIELD_NEXTCALL,
            Job::FIELD_CRON_ID,
            CronTrigger::FIELD_CALL_AT,
            Job::FIELD_STATE,
            Cron::FIELD_FAILURE_COUNT,
            Cron::FIELD_PRIORITY,
        ])?;
        let sql = format!(
            "SELECT cron.{id_column}, now() FROM {cron_table} AS cron \
             WHERE cron.{active_column} \
               AND (cron.{nextcall_column} <= now() OR EXISTS ( \
                   SELECT 1 FROM {trigger_table} AS trigger \
                   WHERE trigger.{cron_id_column} = cron.{id_column} AND trigger.{call_at_column} <= now())) \
               AND NOT EXISTS ( \
                   SELECT 1 FROM {job_table} AS job \
                   WHERE job.{cron_id_column} = cron.{id_column} AND job.{state_column} IN ({pending}, {running})) \
             ORDER BY cron.{failure_count_column}, cron.{priority_column}, cron.{id_column} \
             FOR NO KEY UPDATE SKIP LOCKED"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let mut jobs = Vec::with_capacity(rows.len());
        for row in rows {
            let cron_id: i64 = row.try_get(0)?;
            let now: DateTime<Utc> = row.try_get(1)?;
            jobs.push(Self::queue(environment, cron_id, now).await?);
        }
        Ok(jobs)
    }

    pub async fn enqueue_now(
        environment: &mut Environment,
        cron_id: i64,
    ) -> Result<i64, JobsError> {
        let mut parameters = SqlParameters::new();
        let cron = parameters.push_value(&FieldKind::Integer, &Value::Integer(cron_id))?;
        let pending = parameters.push_text(JobState::Pending.code());
        let running = parameters.push_text(JobState::Running.code());
        let job_table = SqlIdentifier::quote(Job::TABLE)?;
        let cron_table = SqlIdentifier::quote(Cron::TABLE)?;
        let [cron_id_column, id_column, state_column] =
            SqlIdentifier::quote_all([Job::FIELD_CRON_ID, ModelSchema::ID, Job::FIELD_STATE])?;
        let sql = format!(
            "SELECT now(), EXISTS ( \
                 SELECT 1 FROM {job_table} \
                 WHERE {cron_id_column} = {cron_table}.{id_column} AND {state_column} IN ({pending}, {running})) \
             FROM {cron_table} WHERE {id_column} = {cron} FOR NO KEY UPDATE NOWAIT"
        );
        let rows = match environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await
            .map_err(JobsError::from)
        {
            Err(error) if error.has_code(Self::LOCK_NOT_AVAILABLE) => {
                return Err(Self::already_running(environment));
            }
            other => other?,
        };
        let Some(row) = rows.first() else {
            return Err(JobsError::Orm(crisol_orm::OrmError::MissingRecords {
                model: Cron::NAME.to_owned(),
                ids: vec![cron_id],
            }));
        };
        if row.try_get::<bool, _>(1)? {
            return Err(Self::already_running(environment));
        }
        Self::queue(environment, cron_id, row.try_get(0)?).await
    }

    fn already_running(environment: &Environment) -> JobsError {
        JobsError::Orm(environment.user_error(Self::ALREADY_RUNNING))
    }

    async fn queue(
        environment: &mut Environment,
        cron_id: i64,
        now: DateTime<Utc>,
    ) -> Result<i64, JobsError> {
        let crons = environment
            .in_language(TranslatedText::SOURCE_LANGUAGE, async |environment| {
                environment
                    .browse(Cron::NAME, vec![cron_id])
                    .read(environment, &Self::FIELDS)
                    .await
            })
            .await?;
        let Some(cron) = crons.first() else {
            return Err(JobsError::Orm(crisol_orm::OrmError::MissingRecords {
                model: Cron::NAME.to_owned(),
                ids: vec![cron_id],
            }));
        };
        let job = JobQueue::enqueue(environment, Self::job_of(cron_id, cron)?).await?;
        let interval = CronInterval::new(
            cron.get("interval_number")
                .and_then(Value::as_integer)
                .unwrap_or(1),
            FieldReader::read::<IntervalUnit>(cron, Cron::NAME, "interval_type")?,
        );
        if let Some(Value::DateTime(nextcall)) = cron.get("nextcall")
            && *nextcall <= now
        {
            let next = interval.next_call(*nextcall, now);
            environment
                .browse(Cron::NAME, vec![cron_id])
                .write(
                    environment,
                    FieldValues::new().with("nextcall", Value::DateTime(next)),
                )
                .await?;
        }
        let mut parameters = SqlParameters::new();
        let cron = parameters.push_value(&FieldKind::Integer, &Value::Integer(cron_id))?;
        let moment = parameters.push_value(&FieldKind::DateTime, &Value::DateTime(now))?;
        let trigger_table = SqlIdentifier::quote(CronTrigger::TABLE)?;
        let [cron_id_column, call_at_column] =
            SqlIdentifier::quote_all([CronTrigger::FIELD_CRON_ID, CronTrigger::FIELD_CALL_AT])?;
        environment
            .execute(SqlStatement::new(
                format!(
                    "DELETE FROM {trigger_table} WHERE {cron_id_column} = {cron} AND {call_at_column} <= {moment}"
                ),
                parameters,
            ))
            .await?;
        Ok(job)
    }

    fn job_of(cron_id: i64, cron: &FieldValues) -> Result<NewJob, JobsError> {
        let handler = cron
            .get("handler")
            .and_then(Value::as_text)
            .ok_or_else(|| JobsError::UnknownHandler(String::new()))?;
        let mut job = NewJob::new(handler)
            .for_cron(cron_id)
            .max_attempts(1)
            .priority(
                cron.get("priority")
                    .and_then(Value::as_integer)
                    .unwrap_or(NewJob::DEFAULT_PRIORITY),
            );
        if let Some(name) = cron.get("name").and_then(Value::as_text) {
            job = job.named(name);
        }
        if let Some(Value::Json(arguments)) = cron.get("arguments")
            && !arguments.is_null()
        {
            job = job.arguments(arguments.clone());
        }
        if let Some(user_id) = cron.get("user_id").and_then(Value::as_integer) {
            job = job.run_as(user_id);
        }
        Ok(job)
    }
}
