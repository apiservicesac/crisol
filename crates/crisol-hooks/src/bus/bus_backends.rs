use std::sync::Arc;

use crisol_orm::{Registry, RegistryBuilder};

use super::BusBackend;

pub struct BusBackends;

impl BusBackends {
    pub fn register(registry: &mut RegistryBuilder, backend: impl BusBackend + 'static) {
        let backend: Arc<dyn BusBackend> = Arc::new(backend);
        registry.contribute(backend);
    }

    pub fn of(registry: &Registry) -> Option<Arc<dyn BusBackend>> {
        registry
            .contributions::<Arc<dyn BusBackend>>()
            .first()
            .cloned()
    }
}
