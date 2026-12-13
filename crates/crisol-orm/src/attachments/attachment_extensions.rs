use std::sync::Arc;

use crate::{AttachmentExtension, Registry, RegistryBuilder};

pub struct AttachmentExtensions;

impl AttachmentExtensions {
    pub fn register(registry: &mut RegistryBuilder, extension: impl AttachmentExtension + 'static) {
        let extension: Arc<dyn AttachmentExtension> = Arc::new(extension);
        registry.provide(extension);
    }

    pub fn of(registry: &Registry) -> Option<Arc<dyn AttachmentExtension>> {
        registry.service::<Arc<dyn AttachmentExtension>>().cloned()
    }
}
