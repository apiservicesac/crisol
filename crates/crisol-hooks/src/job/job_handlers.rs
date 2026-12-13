use std::sync::Arc;

use crisol_core::CrisolError;
use crisol_orm::{Registry, RegistryBuilder};

use super::JobHandler;

pub struct JobHandlers;

impl JobHandlers {
    pub fn register(registry: &mut RegistryBuilder, handler: impl JobHandler + 'static) {
        let prefix = format!("{}.", registry.current_module());
        let name = handler.name().to_owned();
        if !name.starts_with(&prefix) || name.len() == prefix.len() {
            registry.report_error(CrisolError::InvalidDefinition(format!(
                "job handler `{name}` must be named `{prefix}<name>`"
            )));
            return;
        }
        let taken = registry
            .contributions::<Arc<dyn JobHandler>>()
            .iter()
            .any(|existing| existing.name() == name);
        if taken {
            registry.report_error(CrisolError::InvalidDefinition(format!(
                "job handler `{name}` is registered twice"
            )));
            return;
        }
        let handler: Arc<dyn JobHandler> = Arc::new(handler);
        registry.contribute(handler);
    }

    pub fn find<'a>(registry: &'a Registry, name: &str) -> Option<&'a Arc<dyn JobHandler>> {
        registry
            .contributions::<Arc<dyn JobHandler>>()
            .iter()
            .find(|handler| handler.name() == name)
    }

    pub fn of(registry: &Registry) -> Vec<&Arc<dyn JobHandler>> {
        let mut handlers: Vec<&Arc<dyn JobHandler>> = registry
            .contributions::<Arc<dyn JobHandler>>()
            .iter()
            .collect();
        handlers.sort_by(|left, right| left.name().cmp(right.name()));
        handlers
    }
}
