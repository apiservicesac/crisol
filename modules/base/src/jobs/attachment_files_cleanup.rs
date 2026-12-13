use crisol_core::BoxFuture;
use crisol_hooks::{JobHandler, JobRun};
use crisol_orm::{AttachmentGarbageCollector, Environment, OrmError};

pub struct AttachmentFilesCleanup;

impl AttachmentFilesCleanup {
    pub const NAME: &'static str = "base.attachment_gc";
}

impl JobHandler for AttachmentFilesCleanup {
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
            let Some(store) = environment.services().attachment_store.clone() else {
                return Ok(());
            };
            let removed = AttachmentGarbageCollector::collect(
                environment,
                store.as_ref(),
                AttachmentGarbageCollector::DEFAULT_GRACE,
            )
            .await?;
            tracing::info!(removed, "unreferenced attachment contents deleted");
            Ok(())
        })
    }

    fn autovacuum(&self) -> bool {
        true
    }
}
