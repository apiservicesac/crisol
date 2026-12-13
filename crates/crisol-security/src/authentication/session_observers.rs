use std::sync::Arc;

use crisol_orm::{Environment, OrmError, RegistryBuilder};

use crate::{ClientDescription, SessionObserver, SessionOpening, SessionToken};

pub struct SessionObservers;

impl SessionObservers {
    pub fn register(registry: &mut RegistryBuilder, observer: impl SessionObserver + 'static) {
        let observer: Arc<dyn SessionObserver> = Arc::new(observer);
        registry.contribute(observer);
    }

    pub async fn opened(
        environment: &mut Environment,
        opening: &SessionOpening<'_>,
    ) -> Result<(), OrmError> {
        let registry = environment.registry().clone();
        for observer in registry.contributions::<Arc<dyn SessionObserver>>() {
            observer.opened(environment, opening).await?;
        }
        Ok(())
    }

    pub async fn used(
        environment: &mut Environment,
        token: &SessionToken,
        client: &ClientDescription,
    ) -> Result<(), OrmError> {
        let registry = environment.registry().clone();
        for observer in registry.contributions::<Arc<dyn SessionObserver>>() {
            observer.used(environment, token, client).await?;
        }
        Ok(())
    }
}
