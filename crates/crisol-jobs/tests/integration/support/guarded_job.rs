use crisol_core::BoxFuture;
use crisol_orm::{Environment, JobHandler, JobRun, OrmError};

use super::JobsTestModule;
use super::RecordingJob;

/// Records its run with the permissions of the job's user.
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
