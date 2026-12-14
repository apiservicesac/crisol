use crisol_core::BoxFuture;
use crisol_hooks::{JobHandler, JobRun};
use crisol_orm::{Environment, OrmError};

use crate::services::FetchmailServers;

pub struct FetchmailJob;

impl FetchmailJob {
    pub const NAME: &'static str = "mail.fetchmail";
}

impl JobHandler for FetchmailJob {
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
            FetchmailServers::fetch_confirmed(environment).await?;
            Ok(())
        })
    }
}
