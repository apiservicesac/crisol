use crisol_core::BoxFuture;
use crisol_orm::{AttachmentGarbageCollector, Environment, JobHandler, JobRun, OrmError};

/// `base.attachment_gc`: deletes the stored contents no attachment
/// references, older than an hour (Odoo's `_gc_file_store`, the command
/// `crisol attachment-gc`). Nothing to do without an attachment store.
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
