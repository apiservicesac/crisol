use std::sync::Arc;

use crisol_core::CrisolError;
use crisol_orm::{Environment, RegistryBuilder};

use crate::{IdentityProvider, SecurityError};

pub struct Identities;

impl Identities {
    pub fn register(registry: &mut RegistryBuilder, provider: impl IdentityProvider + 'static) {
        let provider: Arc<dyn IdentityProvider> = Arc::new(provider);
        registry.provide(provider);
    }

    pub(crate) fn provider(
        environment: &Environment,
    ) -> Result<Arc<dyn IdentityProvider>, SecurityError> {
        environment
            .registry()
            .service::<Arc<dyn IdentityProvider>>()
            .cloned()
            .ok_or_else(|| {
                CrisolError::Internal("no installed module provides the users".to_owned()).into()
            })
    }
}
