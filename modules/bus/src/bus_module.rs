use crisol_hooks::{BusBackends, JobHandlers};
use crisol_macros::module;
use crisol_orm::{Module, RegistryBuilder};

use crate::jobs::BusCleanup;
use crate::models::Bus;
use crate::services::BusStorage;

pub struct BusModule;

#[module(manifest = "manifest.toml")]
impl Module for BusModule {
    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(Bus::definition());
        JobHandlers::register(registry, BusCleanup);
        BusBackends::register(registry, BusStorage);
    }
}
