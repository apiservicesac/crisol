use std::time::Duration;

use crisol_orm::{Environment, JobFuture, JobHandler, JobRun};

use super::RecordingJob;

/// Waits `{"milliseconds": n}`, then records its run.
pub(crate) struct SleepingJob;

impl JobHandler for SleepingJob {
    fn run<'a>(&'a self, environment: &'a mut Environment, job: &'a JobRun) -> JobFuture<'a> {
        Box::pin(async move {
            let milliseconds = job.arguments["milliseconds"].as_u64().unwrap_or(0);
            tokio::time::sleep(Duration::from_millis(milliseconds)).await;
            RecordingJob::record(environment, job).await
        })
    }
}
