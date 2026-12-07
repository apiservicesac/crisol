use super::MethodHandler;
use std::sync::Arc;

/// One implementation in a chain and the module that contributed it.
#[derive(Clone)]
pub struct MethodLink {
    pub module: String,
    pub handler: Arc<dyn MethodHandler>,
}
