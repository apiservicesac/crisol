use std::time::Duration;

use crisol_core::BoxFuture;
use crisol_hooks::{JobHandler, JobRun};
use crisol_orm::{Environment, OrmError};

use super::JobsTestModule;
use super::RecordingJob;

pub(crate) struct SleepingJob;

impl JobHandler for SleepingJob {
    fn name(&self) -> &str {
        JobsTestModule::SLEEP
    }

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        job: &'a JobRun,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            let milliseconds = job.arguments["milliseconds"].as_u64().unwrap_or(0);
            tokio::time::sleep(Duration::from_millis(milliseconds)).await;
            RecordingJob::record(environment, job).await
        })
    }
}
