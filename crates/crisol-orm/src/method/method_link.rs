use std::sync::Arc;

use super::MethodHandler;

#[derive(Clone)]
pub struct MethodLink {
    pub module: String,
    pub handler: Arc<dyn MethodHandler>,
}
