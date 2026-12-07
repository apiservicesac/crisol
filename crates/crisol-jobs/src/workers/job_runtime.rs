use std::sync::Arc;

use crisol_orm::{EnvironmentServices, RegistryHandle};
use crisol_security::PermissionEngine;
use sqlx::PgPool;

/// What workers share with the server of the same process: the database,
/// the registry (replaced when modules are installed), the compiled
/// permissions and the environment services.
#[derive(Clone)]
pub struct JobRuntime {
    pub pool: PgPool,
    pub registry: RegistryHandle,
    pub permissions: Arc<PermissionEngine>,
    /// The attachment store, PDF engine and translator of every job's environment.
    pub services: EnvironmentServices,
}
