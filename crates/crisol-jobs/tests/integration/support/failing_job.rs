use crisol_core::{BoxFuture, CrisolError};
use crisol_hooks::{JobHandler, JobRun};
use crisol_orm::{Environment, OrmError};

use super::JobsTestModule;
use super::RecordingJob;

pub(crate) struct FailingJob;

impl FailingJob {
    pub(crate) const MESSAGE: &'static str = "the job failed on purpose";

    pub(crate) fn error() -> OrmError {
        OrmError::Core(CrisolError::Validation(Self::MESSAGE.to_owned()))
    }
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
            Err(Self::error())
        })
    }
}
