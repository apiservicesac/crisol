use crisol_core::{BoxFuture, CrisolError};
use crisol_orm::{Environment, JobHandler, JobRun, OrmError};

use super::JobsTestModule;
use super::RecordingJob;

/// Records its run, then fails: the run is rolled back.
pub(crate) struct FailingJob;

impl FailingJob {
    pub(crate) const MESSAGE: &'static str = "the job failed on purpose";
}

impl JobHandler for FailingJob {
    fn name(&self) -> &str {
        JobsTestModule::FAIL
    }

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        job: &'a JobRun,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            RecordingJob::record(environment, job).await?;
            Err(OrmError::Core(CrisolError::Validation(
                Self::MESSAGE.to_owned(),
            )))
        })
    }
}
