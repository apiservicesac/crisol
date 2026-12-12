use std::sync::Arc;

use super::{MethodExposure, MethodLink};
use crate::access::{NamedPermission, Operation};

#[derive(Clone)]
pub struct MethodChain {
    pub model: String,
    pub method: String,
    pub exposure: MethodExposure,
    pub description: String,
    pub permission: Option<NamedPermission>,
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

    pub(crate) fn with_permission(mut self, permission: Option<NamedPermission>) -> Self {
        self.permission = permission;
        self
    }

    pub fn operation(&self) -> Option<Operation> {
        match (&self.permission, self.exposure) {
            (Some(permission), _) => Some(permission.operation()),
            (None, MethodExposure::Read) => Some(Operation::Read),
            (None, MethodExposure::Write) => Some(Operation::Write),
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

    pub fn call_order(&self) -> Vec<&str> {
        self.links
            .iter()
            .rev()
            .map(|link| link.module.as_str())
            .collect()
    }
}
