use std::sync::{Arc, RwLock};

use super::Registry;

/// The registry every new request and job uses. Installing or uninstalling
/// modules replaces it; requests and jobs already running keep the one they
/// started with.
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
