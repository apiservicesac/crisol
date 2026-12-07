use crisol_orm::{Environment, JobFuture, JobHandler, JobRun};

use crate::services::SmsQueue;

/// `sms.process_queue`: sends the due queued SMS, the job of the "SMS: SMS
/// Queue Manager" scheduled action.
pub struct SmsQueueJob;

impl SmsQueueJob {
    pub const NAME: &'static str = "sms.process_queue";
}

impl JobHandler for SmsQueueJob {
    fn run<'a>(&'a self, environment: &'a mut Environment, job: &'a JobRun) -> JobFuture<'a> {
        let _ = job;
        Box::pin(async move {
            SmsQueue::process(environment).await?;
            Ok(())
        })
    }
}
