use std::fmt;

use crisol_core::StoredDomain;
use crisol_orm::Operation;

use crate::{GrantEffect, GrantScope, GrantedOperations, SecurityError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrantRow {
    pub id: i64,
    pub name: String,
    pub model: String,
    pub effect: GrantEffect,
    pub group_id: Option<i64>,
    pub user_id: Option<i64>,
    pub operations: GrantedOperations,
    pub scope: GrantScope,
    pub domain: Option<StoredDomain>,
}

impl GrantRow {
    pub(crate) const EVERY_MODEL: &'static str = "*";

    pub(crate) fn invalid(name: &str, reason: impl fmt::Display) -> SecurityError {
        SecurityError::InvalidPermission(format!("permission `{name}`: {reason}"))
    }

    pub fn covers(&self, operation: &Operation) -> bool {
        self.operations.covers(operation)
    }

    pub(crate) fn is_on_every_model(&self) -> bool {
        self.model == Self::EVERY_MODEL
    }

    pub(crate) fn restricting_domain(&self) -> Option<&StoredDomain> {
        self.domain
            .as_ref()
            .filter(|domain| !domain.is_everything())
    }

    pub(crate) fn denies_everything(&self) -> bool {
        self.effect == GrantEffect::Deny
            && self.scope == GrantScope::All
            && self.restricting_domain().is_none()
    }
}
