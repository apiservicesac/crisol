use std::future::Future;
use std::pin::Pin;

use super::JobRun;
use crate::{Environment, OrmError};

/// The future returned by a job handler.
pub type JobFuture<'a> = Pin<Box<dyn Future<Output = Result<(), OrmError>> + Send + 'a>>;

/// Work a module runs in the background: queued jobs and scheduled actions
/// (`ir.cron`) name it, as Odoo's server actions name a method. Registered
/// with `RegistryBuilder::job_handler` under `<module>.<name>`
/// (`base.autovacuum`), so only the handlers of installed modules exist.
///
/// A worker runs it in its own transaction, as the job's user: the work
/// commits with the job, or rolls back when it fails.
pub trait JobHandler: Send + Sync {
    fn run<'a>(&'a self, environment: &'a mut Environment, job: &'a JobRun) -> JobFuture<'a>;

    /// Whether base's daily cleanup runs it (Odoo's `@api.autovacuum`).
    fn autovacuum(&self) -> bool {
        false
    }
}
