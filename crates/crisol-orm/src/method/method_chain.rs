use std::sync::Arc;

use super::{MethodExposure, MethodLink};
use crate::access::Operation;

/// Every implementation of a method, from the original (index 0) to the
/// override of the last loaded module. Calls enter at the last link.
#[derive(Clone)]
pub struct MethodChain {
    pub model: String,
    pub method: String,
    pub exposure: MethodExposure,
    pub description: String,
    /// The named permission of the method, see `MethodDefinition::permission`.
    pub permission: Option<String>,
    links: Arc<[MethodLink]>,
}

impl MethodChain {
    pub fn new(
        model: &str,
        method: &str,
        exposure: MethodExposure,
        description: &str,
        links: Vec<MethodLink>,
    ) -> Self {
        Self {
            model: model.to_owned(),
            method: method.to_owned(),
            exposure,
            description: description.to_owned(),
            permission: None,
            links: links.into(),
        }
    }

    pub(crate) fn with_permission(mut self, permission: Option<String>) -> Self {
        self.permission = permission;
        self
    }

    /// The operation a caller needs on the records: the named permission's,
    /// else `read` or `write` after the exposure; none for private methods.
    pub fn operation(&self) -> Option<&str> {
        match (&self.permission, self.exposure) {
            (Some(permission), _) => Operation::from_permission(&self.model, permission),
            (None, MethodExposure::Read) => Some(Operation::READ),
            (None, MethodExposure::Write) => Some(Operation::WRITE),
            (None, MethodExposure::Private) => None,
        }
    }

    pub fn link(&self, position: usize) -> &MethodLink {
        &self.links[position]
    }

    pub fn len(&self) -> usize {
        self.links.len()
    }

    pub fn is_empty(&self) -> bool {
        self.links.is_empty()
    }

    /// Modules in call order: the outermost override first, the original last.
    pub fn call_order(&self) -> Vec<&str> {
        self.links
            .iter()
            .rev()
            .map(|link| link.module.as_str())
            .collect()
    }
}
