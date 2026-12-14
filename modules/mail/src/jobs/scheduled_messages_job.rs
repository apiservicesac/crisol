use crisol_core::BoxFuture;
use crisol_hooks::{JobHandler, JobRun};
use crisol_orm::{Environment, OrmError};

use crate::services::ScheduledMessages;

pub struct ScheduledMessagesJob;

impl ScheduledMessagesJob {
    pub const NAME: &'static str = "mail.post_scheduled_messages";
}

impl JobHandler for ScheduledMessagesJob {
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
            ScheduledMessages::post_due(environment).await?;
            Ok(())
        })
    }
}
