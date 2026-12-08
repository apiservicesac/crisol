use crisol_core::BoxFuture;

use crate::{Environment, OrmError};

/// A step of a module's versioned migrations (Odoo's
/// `migrations/<version>/pre-*.py` and `post-*.py`), written in Rust.
/// When an installed module is updated from version A to version B, every
/// migration with A < `version()` <= B runs, in version order: `pre`
/// before the schema of the new code is synchronized (rename or convert a
/// column before the ORM adds the new one), `post` once the module's data
/// files are loaded (fill new fields, fix records). A fresh install runs
/// none: the module's data already is at its version. Tables are never
/// dropped for the module: a migration says what to do with old data.
pub trait ModuleMigration: Send + Sync {
    /// The module version this migration brings the database to (`1.1.0`).
    fn version(&self) -> &str;

    fn pre<'a>(&'a self, environment: &'a mut Environment) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = environment;
        Box::pin(async { Ok(()) })
    }

    fn post<'a>(&'a self, environment: &'a mut Environment) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = environment;
        Box::pin(async { Ok(()) })
    }
}
