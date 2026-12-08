use std::sync::Arc;

use crate::MethodHandler;

/// A module's override of a method declared by a module it depends on
/// (`#[override_of]`), before the registry chains it.
pub(crate) struct MethodOverride {
    pub(crate) module: String,
    pub(crate) model: String,
    pub(crate) method: String,
    pub(crate) handler: Arc<dyn MethodHandler>,
}
