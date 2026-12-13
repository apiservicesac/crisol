use std::sync::Arc;

use crisol_orm::{Environment, OrmError, RegistryBuilder};
use serde_json::{Map, Value as Json};

use crate::{SessionInfoProvider, UserContext};

pub struct SessionInfoProviders;

impl SessionInfoProviders {
    pub fn register(registry: &mut RegistryBuilder, provider: impl SessionInfoProvider + 'static) {
        let provider: Arc<dyn SessionInfoProvider> = Arc::new(provider);
        registry.contribute(provider);
    }

    pub async fn describe(
        environment: &mut Environment,
        user: &UserContext,
    ) -> Result<Map<String, Json>, OrmError> {
        let registry = environment.registry().clone();
        let mut info = Map::new();
        for provider in registry.contributions::<Arc<dyn SessionInfoProvider>>() {
            info.extend(provider.describe(environment, user).await?);
        }
        Ok(info)
    }
}
