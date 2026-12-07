use crisol_core::BoxFuture;

use super::JobRun;
use crate::{Environment, OrmError};

/// Work a module runs in the background: queued jobs and scheduled actions
/// (`ir.cron`) name it, as Odoo's server actions name a method. Registered
/// with `RegistryBuilder::job` under its `name`, `<module>.<name>`
/// (`base.autovacuum`), so only the handlers of installed modules exist.
///
/// A worker runs it in its own transaction, as the job's user: the work
/// commits with the job, or rolls back when it fails.
pub trait JobHandler: Send + Sync {
    /// The name jobs and scheduled actions call it by: `<module>.<name>`.
    fn name(&self) -> &str;

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        job: &'a JobRun,
    ) -> BoxFuture<'a, Result<(), OrmError>>;

    /// Whether base's daily cleanup runs it (Odoo's `@api.autovacuum`).
    fn autovacuum(&self) -> bool {
        false
    }
}
