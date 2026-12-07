use crisol_core::BoxFuture;
use crisol_orm::{Environment, JobHandler, JobRun, OrmError, TransientVacuum};

/// `base.transient_vacuum`: deletes the old rows of every transient model
/// (Odoo's `_transient_vacuum` autovacuum).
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
