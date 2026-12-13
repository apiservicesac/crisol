use std::sync::Arc;

use crisol_orm::{Registry, RegistryBuilder};

use crate::SecondFactorProvider;

pub struct SecondFactors;

impl SecondFactors {
    pub fn register(registry: &mut RegistryBuilder, provider: impl SecondFactorProvider + 'static) {
        let provider: Arc<dyn SecondFactorProvider> = Arc::new(provider);
        registry.provide(provider);
    }

    pub fn provider(registry: &Registry) -> Option<Arc<dyn SecondFactorProvider>> {
        registry.service::<Arc<dyn SecondFactorProvider>>().cloned()
    }
}
