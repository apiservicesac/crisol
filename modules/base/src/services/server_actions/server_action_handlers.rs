use std::sync::Arc;

use crisol_orm::{Environment, RegistryBuilder};

use super::ServerActionHandler;

pub struct ServerActionHandlers;

impl ServerActionHandlers {
    pub fn register(registry: &mut RegistryBuilder, handler: impl ServerActionHandler + 'static) {
        let handler: Arc<dyn ServerActionHandler> = Arc::new(handler);
        registry.contribute(handler);
    }

    pub(crate) fn find(
        environment: &Environment,
        state: &str,
    ) -> Option<Arc<dyn ServerActionHandler>> {
        environment
            .registry()
            .contributions::<Arc<dyn ServerActionHandler>>()
            .iter()
            .rev()
            .find(|handler| handler.state() == state)
            .cloned()
    }
}
