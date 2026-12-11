use super::MethodHandler;
use std::sync::Arc;

#[derive(Clone)]
pub struct MethodLink {
    pub module: String,
    pub handler: Arc<dyn MethodHandler>,
}
