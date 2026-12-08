use crisol_orm::Environment;
use serde::Deserialize;

/// The context keys a search request may carry, as Odoo's: `active_test`
/// false (an action's `{'active_test': False}`) finds archived records too.
#[derive(Debug, Default, Deserialize)]
pub(crate) struct RequestContext {
    pub active_test: Option<bool>,
}

impl RequestContext {
    pub(crate) fn apply(&self, environment: &mut Environment) {
        if let Some(active_test) = self.active_test {
            environment.context_mut().set_active_test(active_test);
        }
    }
}
