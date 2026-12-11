use chrono::{DateTime, Utc};
use crisol_core::{CodeTerm, FieldKind, FieldValues, Value};
use crisol_orm::Environment;
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement, TranslatedText};
use sqlx::Row;

use crate::{
    Cron, CronInterval, CronTrigger, IntervalUnit, Job, JobQueue, JobState, JobsError, NewJob,
};

/// Turns scheduled actions into jobs. A cron is due when it is active and
/// its next call or one of its triggers has come, and it has no job pending
/// or running; queuing its job moves the next call past now and deletes
/// the triggers served, in the same transaction. Crons are locked with
/// `FOR NO KEY UPDATE SKIP LOCKED` in a `REPEATABLE READ` transaction, so
/// two workers never queue the same call: one skips the rows the other
/// holds, and fails to lock a row the other changed since its snapshot.
pub struct CronScheduler;

impl CronScheduler {
    /// What a cron's job is given; `lastcall` reaches the handler from the cron.
    pub const FIELDS: [&'static str; 8] = [
        "name",
        "handler",
        "arguments",
        "priority",
        "user_id",
        "interval_number",
        "interval_type",
        "nextcall",
    ];
    /// PostgreSQL's SQLSTATE when `NOWAIT` finds the row locked.
    pub(crate) const LOCK_NOT_AVAILABLE: &'static str = "55P03";
    pub const ALREADY_RUNNING: CodeTerm =
        CodeTerm::new("base", "This scheduled action is already running.", file!());
    pub const MESSAGES: [CodeTerm; 1] = [Self::ALREADY_RUNNING];

    /// Queues a job for every due cron; returns the jobs. `environment` must
    /// be a new transaction: its isolation is set first.
    pub async fn enqueue_due(environment: &mut Environment) -> Result<Vec<i64>, JobsError> {
        environment
            .execute(SqlStatement::without_parameters(
                "SET TRANSACTION ISOLATION LEVEL REPEATABLE READ".to_owned(),
            ))
            .await?;
        let mut parameters = SqlParameters::new();
        let pending = parameters.push_text(JobState::Pending.as_str());
        let running = parameters.push_text(JobState::Running.as_str());
        let trigger_table = SqlIdentifier::quote(CronTrigger::TABLE)?;
        let job_table = SqlIdentifier::quote(Job::TABLE)?;
        let cron_table = SqlIdentifier::quote(Cron::TABLE)?;
        let sql = format!(
            "SELECT \"cron\".\"id\", now() FROM {cron_table} AS \"cron\" \
             WHERE \"cron\".\"active\" \
               AND (\"cron\".\"nextcall\" <= now() OR EXISTS ( \
                   SELECT 1 FROM {trigger_table} AS \"trigger\" \
                   WHERE \"trigger\".\"cron_id\" = \"cron\".\"id\" AND \"trigger\".\"call_at\" <= now())) \
               AND NOT EXISTS ( \
                   SELECT 1 FROM {job_table} AS \"job\" \
                   WHERE \"job\".\"cron_id\" = \"cron\".\"id\" AND \"job\".\"state\" IN ({pending}, {running})) \
             ORDER BY \"cron\".\"failure_count\", \"cron\".\"priority\", \"cron\".\"id\" \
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

    /// Run Manually: queues the cron's job now, active or not, unless it is
    /// being scheduled or already has a job pending or running.
    pub async fn enqueue_now(
        environment: &mut Environment,
        cron_id: i64,
    ) -> Result<i64, JobsError> {
        let mut parameters = SqlParameters::new();
        let cron = parameters.push_value(&FieldKind::Integer, &Value::Integer(cron_id))?;
        let pending = parameters.push_text(JobState::Pending.as_str());
        let running = parameters.push_text(JobState::Running.as_str());
        let job_table = SqlIdentifier::quote(Job::TABLE)?;
        let cron_table = SqlIdentifier::quote(Cron::TABLE)?;
        let sql = format!(
            "SELECT now(), EXISTS ( \
                 SELECT 1 FROM {job_table} \
                 WHERE \"cron_id\" = {cron_table}.\"id\" AND \"state\" IN ({pending}, {running})) \
             FROM {cron_table} WHERE \"id\" = {cron} FOR NO KEY UPDATE NOWAIT"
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

    /// Queues the job of a locked cron, named in English as Odoo's
    /// `cron_name`, moves its next call past `now` when it has come, and
    /// deletes the triggers that have come.
    async fn queue(
        environment: &mut Environment,
        cron_id: i64,
        now: DateTime<Utc>,
    ) -> Result<i64, JobsError> {
        let language = environment.context().language().to_owned();
        environment
            .context_mut()
            .set_language(TranslatedText::SOURCE_LANGUAGE);
        let crons = environment
            .browse(Cron::NAME, vec![cron_id])
            .read(environment, &Self::FIELDS)
            .await;
        environment.context_mut().set_language(&language);
        let crons = crons?;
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
            IntervalUnit::from_name(
                cron.get("interval_type")
                    .and_then(Value::as_text)
                    .unwrap_or_default(),
            )?,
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
        environment
            .execute(SqlStatement::new(
                format!(
                    "DELETE FROM {trigger_table} WHERE \"cron_id\" = {cron} AND \"call_at\" <= {moment}"
                ),
                parameters,
            ))
            .await?;
        Ok(job)
    }

    /// The job of a cron: its handler, arguments, priority and user, run once
    /// (a failure waits for the next call, as in Odoo).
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
