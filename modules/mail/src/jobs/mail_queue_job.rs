use crisol_core::BoxFuture;
use crisol_orm::{Environment, JobHandler, JobRun, OrmError};

use crate::services::MailQueue;

/// `mail.process_email_queue`: sends the due outgoing emails, the job of
/// the "Mail: Email Queue Manager" scheduled action.
pub struct MailQueueJob;

impl MailQueueJob {
    pub const NAME: &'static str = "mail.process_email_queue";
}

impl JobHandler for MailQueueJob {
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
            MailQueue::process(environment).await?;
            Ok(())
        })
    }
}
