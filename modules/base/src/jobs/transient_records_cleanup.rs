use crisol_core::BoxFuture;
use crisol_hooks::{JobHandler, JobRun};
use crisol_orm::{Environment, OrmError, TransientVacuum};

pub struct TransientRecordsCleanup;

impl TransientRecordsCleanup {
    pub const NAME: &'static str = "base.transient_vacuum";
}

impl JobHandler for TransientRecordsCleanup {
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
            let deleted = TransientVacuum::vacuum_all(environment).await?;
            tracing::info!(deleted, "transient records vacuumed");
            Ok(())
        })
    }

    fn autovacuum(&self) -> bool {
        true
    }
}
