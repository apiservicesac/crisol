use crisol_core::{BoxFuture, FieldValues};
use crisol_hooks::{JobHandler, JobRun};
use crisol_orm::{Environment, OrmError};

use super::JobsTestModule;

pub(crate) struct RecordingJob;

impl RecordingJob {
    pub(crate) async fn record(
        environment: &mut Environment,
        job: &JobRun,
    ) -> Result<(), OrmError> {
        environment
            .as_superuser(async |environment| Self::create(environment, job).await)
            .await
    }

    pub(crate) async fn create(
        environment: &mut Environment,
        job: &JobRun,
    ) -> Result<(), OrmError> {
        environment
            .create(
                JobsTestModule::RUN_MODEL,
                vec![
                    FieldValues::new()
                        .with("job_id", job.job_id)
                        .with("attempt", job.attempt),
                ],
            )
            .await?;
        Ok(())
    }
}

impl JobHandler for RecordingJob {
    fn name(&self) -> &str {
        JobsTestModule::RECORD
    }

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        job: &'a JobRun,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::record(environment, job))
    }
}
