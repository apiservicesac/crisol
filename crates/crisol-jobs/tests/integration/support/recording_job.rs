use crisol_core::{BoxFuture, FieldValues};
use crisol_orm::{Environment, JobHandler, JobRun, OrmError};

use super::JobsTestModule;

/// Creates a `jobs_test.run` row naming the job and the attempt, as the
/// superuser.
pub(crate) struct RecordingJob;

impl RecordingJob {
    pub(crate) async fn record(
        environment: &mut Environment,
        job: &JobRun,
    ) -> Result<(), OrmError> {
        environment.enter_sudo();
        let recorded = Self::create(environment, job).await;
        environment.leave_sudo();
        recorded
    }

    /// The row, with the environment's permissions.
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
    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        job: &'a JobRun,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::record(environment, job))
    }
}
