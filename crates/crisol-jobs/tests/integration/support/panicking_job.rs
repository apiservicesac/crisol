use crisol_core::BoxFuture;
use crisol_orm::{Environment, JobHandler, JobRun, OrmError};

use super::JobsTestModule;

/// Panics: a handler bug the worker must survive.
pub(crate) struct PanickingJob;

impl JobHandler for PanickingJob {
    fn name(&self) -> &str {
        JobsTestModule::PANIC
    }

    fn run<'a>(
        &'a self,
        _environment: &'a mut Environment,
        _job: &'a JobRun,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move { panic!("the handler panicked on purpose") })
    }
}
