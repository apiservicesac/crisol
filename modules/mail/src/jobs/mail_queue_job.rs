use crisol_core::BoxFuture;
use crisol_hooks::{JobHandler, JobRun};
use crisol_orm::{Environment, OrmError};

use crate::services::MailQueue;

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
