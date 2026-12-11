use crisol_orm::Environment;

use crate::{CronScheduler, JobRecovery, JobRuntime, JobsError, Shutdown, WorkerSettings};

/// Every `poll_interval`: queues the jobs of the due scheduled actions and
/// takes back the jobs of workers that died. Each worker process runs one;
/// the locking makes several of them safe.
pub(crate) struct SchedulerWorker {
    runtime: JobRuntime,
    settings: WorkerSettings,
}

impl SchedulerWorker {
    /// PostgreSQL's SQLSTATE when a `REPEATABLE READ` transaction finds a
    /// row changed by another one: another worker queued that cron.
    pub(crate) const SERIALIZATION_FAILURE: &'static str = "40001";

    pub(crate) fn new(runtime: JobRuntime, settings: WorkerSettings) -> Self {
        Self { runtime, settings }
    }

    pub(crate) async fn run(self, mut shutdown: Shutdown) {
        while !shutdown.is_requested() {
            match self.schedule().await {
                Ok(jobs) if !jobs.is_empty() => {
                    tracing::debug!(?jobs, "scheduled actions queued");
                }
                Ok(_) => {}
                Err(error) if error.has_code(Self::SERIALIZATION_FAILURE) => {
                    tracing::debug!("another worker queued a scheduled action first");
                }
                Err(error) => tracing::warn!(%error, "queuing scheduled actions failed"),
            }
            if let Err(error) = self.recover().await {
                tracing::warn!(%error, "recovering stuck jobs failed");
            }
            shutdown.sleep(self.settings.poll_interval).await;
        }
    }

    /// Queues the due scheduled actions in a transaction of its own.
    pub(crate) async fn schedule(&self) -> Result<Vec<i64>, JobsError> {
        let mut environment = self.environment().await?;
        let jobs = CronScheduler::enqueue_due(&mut environment).await?;
        environment.commit().await?;
        Ok(jobs)
    }

    /// Takes back stuck jobs in a transaction of its own.
    pub(crate) async fn recover(&self) -> Result<Vec<i64>, JobsError> {
        let mut environment = self.environment().await?;
        let jobs = JobRecovery::recover(&mut environment).await?;
        environment.commit().await?;
        Ok(jobs)
    }

    async fn environment(&self) -> Result<Environment, JobsError> {
        Ok(Environment::begin_with(
            self.runtime.registry.current(),
            &self.runtime.pool,
            &self.runtime.services,
        )
        .await?)
    }
}
