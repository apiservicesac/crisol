use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crisol_orm::{AccessRule, FieldAccess};

use crate::GrantRow;

/// What one subject may do on one model: the grants that apply to them,
/// their field access, and the rules compiled so far, one per operation.
#[derive(Debug)]
pub struct ModelPermissions {
    pub grants: Vec<GrantRow>,
    pub field_access: Arc<FieldAccess>,
    rules: Mutex<HashMap<String, Arc<AccessRule>>>,
}

impl ModelPermissions {
    pub fn new(grants: Vec<GrantRow>, field_access: FieldAccess) -> Self {
        Self {
            grants,
            field_access: Arc::new(field_access),
            rules: Mutex::new(HashMap::new()),
        }
    }

    pub fn rule(&self, operation: &str) -> Option<Arc<AccessRule>> {
        self.rules
            .lock()
            .ok()
            .and_then(|rules| rules.get(operation).cloned())
    }

    pub(crate) fn store_rule(&self, operation: &str, rule: Arc<AccessRule>) {
        if let Ok(mut rules) = self.rules.lock() {
            rules.insert(operation.to_owned(), rule);
        }
    }
}
