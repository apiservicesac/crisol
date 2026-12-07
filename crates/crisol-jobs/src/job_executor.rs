use std::time::Duration;

use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_orm::{Environment, JobHandler};
use crisol_security::UserContextLoader;

use crate::{ClaimedJob, JobOutcome, JobRuntime, JobState, JobsError};

/// Runs a claimed job: in a transaction of its own that holds the job's
/// row, as the job's user with their permissions (the superuser without
/// one), within the timeout. The work and the job's `done` commit together;
/// a failure rolls the work back and is recorded in a new transaction.
#[derive(Clone)]
pub struct JobExecutor {
    runtime: JobRuntime,
    timeout: Duration,
}

impl JobExecutor {
    pub fn new(runtime: JobRuntime, timeout: Duration) -> Self {
        Self { runtime, timeout }
    }

    /// Returns the job's state after the run: `done`, `pending` (to be
    /// retried), `failed`, or `running` when the claim was taken back.
    pub async fn execute(&self, job: &ClaimedJob) -> Result<JobState, JobsError> {
        let registry = self.runtime.registry.current();
        let Some(handler) = registry.job_handler(&job.handler).cloned() else {
            let error = JobsError::UnknownHandler(job.handler.clone());
            return self.record_failure(job, &error.to_string()).await;
        };
        let mut environment = Environment::begin(registry, &self.runtime.pool).await?;
        if !JobOutcome::lock(&mut environment, job).await? {
            environment.rollback().await?;
            return Ok(JobState::Running);
        }
        let environment = match self.prepare(environment, job).await {
            Ok(environment) => environment,
            Err(error) => return self.record_failure(job, &error.to_string()).await,
        };
        let error = match self.run(environment, handler.as_ref(), job).await {
            Ok(()) => return Ok(JobState::Done),
            Err(error) => error,
        };
        self.record_failure(job, &error).await
    }

    /// Records a run that did not finish (an unknown handler, an error, a
    /// timeout, a panic) in a new transaction.
    pub async fn record_failure(
        &self,
        job: &ClaimedJob,
        error: &str,
    ) -> Result<JobState, JobsError> {
        tracing::warn!(job_id = job.id, handler = %job.handler, attempt = job.attempt, %error, "job failed");
        let mut environment =
            Environment::begin(self.runtime.registry.current(), &self.runtime.pool).await?;
        let state = JobOutcome::fail(&mut environment, job, error).await?;
        environment.commit().await?;
        Ok(state)
    }

    /// Runs the handler and commits; answers the error message otherwise.
    async fn run(
        &self,
        mut environment: Environment,
        handler: &dyn JobHandler,
        job: &ClaimedJob,
    ) -> Result<(), String> {
        let run = job.run();
        match tokio::time::timeout(self.timeout, handler.run(&mut environment, &run)).await {
            Ok(Ok(())) => {}
            Ok(Err(error)) => {
                let _ = environment.rollback().await;
                return Err(error.to_string());
            }
            Err(_) => {
                return Err(format!(
                    "The job ran longer than {} seconds.",
                    self.timeout.as_secs()
                ));
            }
        }
        JobOutcome::succeed(&mut environment, job)
            .await
            .map_err(|error| error.to_string())?;
        environment
            .commit()
            .await
            .map_err(|error| error.to_string())
    }

    /// The statement timeout, the attachment store, and the job's user with
    /// their companies, language, timezone and permissions.
    async fn prepare(
        &self,
        mut environment: Environment,
        job: &ClaimedJob,
    ) -> Result<Environment, JobsError> {
        let mut parameters = SqlParameters::new();
        let milliseconds = parameters.push_text(&self.timeout.as_millis().to_string());
        environment
            .execute(SqlStatement::new(
                format!("SELECT set_config('statement_timeout', {milliseconds}, true)"),
                parameters,
            ))
            .await?;
        if let Some(store) = &self.runtime.attachment_store {
            environment = environment.with_attachment_store(store.clone());
        }
        if let Some(engine) = &self.runtime.pdf_engine {
            environment = environment.with_pdf_engine(engine.clone());
        }
        if let Some(translator) = &self.runtime.translator {
            environment = environment.with_translator(translator.clone());
        }
        let Some(user_id) = job.user_id else {
            return Ok(environment);
        };
        let user = UserContextLoader::load(&mut environment, user_id).await?;
        let policy = self
            .runtime
            .permissions
            .policy(&mut environment, &user)
            .await?;
        if let Some(timezone) = &user.timezone {
            environment = environment.with_timezone(timezone);
        }
        Ok(environment
            .with_user(user.user_id)
            .with_companies(user.company_ids.clone())
            .with_company(user.company_id)
            .with_language(&user.language)
            .with_access_policy(policy))
    }
}
