use std::sync::Arc;

use crate::MethodHandler;

pub(crate) struct MethodOverride {
    pub(crate) module: String,
    pub(crate) model: String,
    pub(crate) method: String,
    pub(crate) handler: Arc<dyn MethodHandler>,
}
