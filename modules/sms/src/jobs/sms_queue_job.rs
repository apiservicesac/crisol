use crisol_core::BoxFuture;
use crisol_orm::{Environment, JobHandler, JobRun, OrmError};

use crate::services::SmsQueue;

/// `sms.process_queue`: sends the due queued SMS, the job of the "SMS: SMS
/// Queue Manager" scheduled action.
pub struct SmsQueueJob;

impl SmsQueueJob {
    pub const NAME: &'static str = "sms.process_queue";
}

impl JobHandler for SmsQueueJob {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        job: &'a JobRun,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = job;
        Box::pin(async move {
            SmsQueue::process(environment).await?;
            Ok(())
        })
    }
}
