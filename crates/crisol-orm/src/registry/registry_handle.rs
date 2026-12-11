use std::sync::{Arc, RwLock};

use super::Registry;

#[derive(Clone)]
pub struct RegistryHandle {
    current: Arc<RwLock<Arc<Registry>>>,
}

impl RegistryHandle {
    pub fn new(registry: Arc<Registry>) -> Self {
        Self {
            current: Arc::new(RwLock::new(registry)),
        }
    }

    pub fn current(&self) -> Arc<Registry> {
        match self.current.read() {
            Ok(registry) => registry.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        }
    }

    pub fn replace(&self, registry: Arc<Registry>) {
        match self.current.write() {
            Ok(mut current) => *current = registry,
            Err(poisoned) => *poisoned.into_inner() = registry,
        }
    }
}
