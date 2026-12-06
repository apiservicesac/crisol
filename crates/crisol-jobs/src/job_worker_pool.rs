use tokio::task::JoinSet;

use crate::{JobRuntime, JobWorker, SchedulerWorker, Shutdown, WorkerSettings};

/// The background side of a process (`crisol serve --role worker|all`):
/// `concurrency` job workers and one scheduler, until the shutdown is
/// requested and every running job has finished.
pub struct JobWorkerPool {
    runtime: JobRuntime,
    settings: WorkerSettings,
}

impl JobWorkerPool {
    pub fn new(runtime: JobRuntime, settings: WorkerSettings) -> Self {
        Self { runtime, settings }
    }

    pub async fn run(self, shutdown: Shutdown) {
        let mut tasks = JoinSet::new();
        for number in 1..=self.settings.concurrency.max(1) {
            let name = format!("{}/{number}", self.settings.name);
            let worker = JobWorker::new(self.runtime.clone(), self.settings.clone(), name);
            tasks.spawn(worker.run(shutdown.clone()));
        }
        let scheduler = SchedulerWorker::new(self.runtime.clone(), self.settings.clone());
        tasks.spawn(scheduler.run(shutdown));
        tracing::info!(
            workers = self.settings.concurrency,
            name = %self.settings.name,
            "job workers started"
        );
        while tasks.join_next().await.is_some() {}
        tracing::info!("job workers stopped");
    }
}
