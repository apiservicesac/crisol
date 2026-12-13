use crisol_core::BoxFuture;
use crisol_hooks::{JobHandler, JobRun};
use crisol_orm::{Environment, OrmError};

use super::JobsTestModule;
use super::RecordingJob;

pub(crate) struct GuardedJob;

impl JobHandler for GuardedJob {
    fn name(&self) -> &str {
        JobsTestModule::GUARDED
    }

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        job: &'a JobRun,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(RecordingJob::create(environment, job))
    }
}
