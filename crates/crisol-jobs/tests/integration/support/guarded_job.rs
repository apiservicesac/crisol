use crisol_orm::{Environment, JobFuture, JobHandler, JobRun};

use super::RecordingJob;

/// Records its run with the permissions of the job's user.
pub(crate) struct GuardedJob;

impl JobHandler for GuardedJob {
    fn run<'a>(&'a self, environment: &'a mut Environment, job: &'a JobRun) -> JobFuture<'a> {
        Box::pin(RecordingJob::create(environment, job))
    }
}
