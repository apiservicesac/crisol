use std::sync::Arc;

use crisol_orm::{EnvironmentServices, RegistryHandle};
use crisol_security::PermissionEngine;
use sqlx::PgPool;

#[derive(Clone)]
pub struct JobRuntime {
    pub pool: PgPool,
    pub registry: RegistryHandle,
    pub permissions: Arc<PermissionEngine>,
    pub services: EnvironmentServices,
}
