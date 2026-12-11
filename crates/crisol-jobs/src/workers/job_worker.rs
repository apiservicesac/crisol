use crisol_orm::Environment;

use crate::{ClaimedJob, JobClaimer, JobExecutor, JobRuntime, JobsError, Shutdown, WorkerSettings};

/// One job at a time: claims the next job, runs it, and looks again at once;
/// sleeps `poll_interval` when the queue is empty. On shutdown it finishes
/// its job and stops.
pub(crate) struct JobWorker {
    runtime: JobRuntime,
    settings: WorkerSettings,
    name: String,
}

impl JobWorker {
    pub(crate) fn new(runtime: JobRuntime, settings: WorkerSettings, name: String) -> Self {
        Self {
            runtime,
            settings,
            name,
        }
    }

    pub(crate) async fn run(self, mut shutdown: Shutdown) {
        let executor = JobExecutor::new(self.runtime.clone(), self.settings.job_timeout);
        while !shutdown.is_requested() {
            match self.claim().await {
                Ok(Some(job)) => {
                    Self::execute(&executor, job).await;
                    continue;
                }
                Ok(None) => {}
                Err(error) => tracing::warn!(worker = %self.name, %error, "claiming a job failed"),
            }
            shutdown.sleep(self.settings.poll_interval).await;
        }
    }

    /// Claims the next job in a short transaction of its own.
    pub(crate) async fn claim(&self) -> Result<Option<ClaimedJob>, JobsError> {
        let mut environment = Environment::begin_with(
            self.runtime.registry.current(),
            &self.runtime.pool,
            &self.runtime.services,
        )
        .await?;
        let job = JobClaimer::claim(&mut environment, &self.name, self.settings.lease).await?;
        environment.commit().await?;
        Ok(job)
    }

    /// Runs the job in a task of its own, so a handler that panics fails its
    /// job instead of stopping the worker.
    async fn execute(executor: &JobExecutor, job: ClaimedJob) {
        let task_executor = executor.clone();
        let task_job = job.clone();
        let outcome = tokio::spawn(async move { task_executor.execute(&task_job).await }).await;
        let result = match outcome {
            Ok(result) => result,
            Err(error) => {
                executor
                    .record_failure(&job, &format!("The job handler stopped: {error}"))
                    .await
            }
        };
        match result {
            Ok(state) => tracing::debug!(job_id = job.id, state = state.as_str(), "job ran"),
            Err(error) => tracing::warn!(job_id = job.id, %error, "running a job failed"),
        }
    }
}
