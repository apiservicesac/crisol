use std::time::Duration;

use crisol_hooks::{JobHandler, JobHandlers};
use crisol_orm::Environment;
use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_security::UserContextLoader;

use crate::{ClaimedJob, JobFailure, JobOutcome, JobRuntime, JobState, JobsError};

#[derive(Clone)]
pub struct JobExecutor {
    runtime: JobRuntime,
    timeout: Duration,
}

impl JobExecutor {
    pub fn new(runtime: JobRuntime, timeout: Duration) -> Self {
        Self { runtime, timeout }
    }

    pub async fn execute(&self, job: &ClaimedJob) -> Result<JobState, JobsError> {
        let registry = self.runtime.registry.current();
        let Some(handler) = JobHandlers::find(&registry, &job.handler).cloned() else {
            let error = JobsError::UnknownHandler(job.handler.clone());
            return self
                .record_failure(job, &JobFailure::Preparation(error))
                .await;
        };
        let mut environment =
            Environment::begin_with(registry, &self.runtime.pool, &self.runtime.services).await?;
        if !JobOutcome::lock(&mut environment, job).await? {
            environment.rollback().await?;
            return Ok(JobState::Running);
        }
        let environment = match self.prepare(environment, job).await {
            Ok(environment) => environment,
            Err(error) => {
                return self
                    .record_failure(job, &JobFailure::Preparation(error))
                    .await;
            }
        };
        let failure = match self.run(environment, handler.as_ref(), job).await {
            Ok(()) => return Ok(JobState::Done),
            Err(failure) => failure,
        };
        self.record_failure(job, &failure).await
    }

    pub(crate) async fn record_failure(
        &self,
        job: &ClaimedJob,
        failure: &JobFailure,
    ) -> Result<JobState, JobsError> {
        tracing::warn!(job_id = job.id, handler = %job.handler, attempt = job.attempt, error = %failure, "job failed");
        let mut environment = Environment::begin_with(
            self.runtime.registry.current(),
            &self.runtime.pool,
            &self.runtime.services,
        )
        .await?;
        let state = JobOutcome::fail(&mut environment, job, failure).await?;
        environment.commit().await?;
        Ok(state)
    }

    async fn run(
        &self,
        mut environment: Environment,
        handler: &dyn JobHandler,
        job: &ClaimedJob,
    ) -> Result<(), JobFailure> {
        let run = job.run();
        match tokio::time::timeout(self.timeout, handler.run(&mut environment, &run)).await {
            Ok(Ok(())) => {}
            Ok(Err(error)) => {
                let _ = environment.rollback().await;
                return Err(JobFailure::Handler(error));
            }
            Err(_) => {
                return Err(JobFailure::Timeout(self.timeout));
            }
        }
        JobOutcome::succeed(&mut environment, job)
            .await
            .map_err(JobFailure::Commit)?;
        environment
            .commit()
            .await
            .map_err(|error| JobFailure::Commit(error.into()))
    }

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
        let Some(user_id) = job.user_id else {
            return Ok(environment);
        };
        let user = UserContextLoader::load(&mut environment, user_id).await?;
        let policy = self
            .runtime
            .permissions
            .policy(&mut environment, &user)
            .await?;
        Ok(user.enter(environment, policy))
    }
}
