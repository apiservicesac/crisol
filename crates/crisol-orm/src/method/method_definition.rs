use std::sync::Arc;

use super::{MethodExposure, MethodHandler};

#[derive(Clone)]
pub struct MethodDefinition {
    pub handler: Arc<dyn MethodHandler>,
    pub exposure: MethodExposure,
    pub description: String,
    pub permission: Option<String>,
}

impl MethodDefinition {
    pub fn new(
        handler: Arc<dyn MethodHandler>,
        exposure: MethodExposure,
        description: &str,
    ) -> Self {
        Self {
            handler,
            exposure,
            description: description.to_owned(),
            permission: None,
        }
    }

    pub fn permission(mut self, permission: &str) -> Self {
        self.permission = Some(permission.to_owned());
        self
    }
}
