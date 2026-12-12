use std::fmt;

use crisol_core::StoredDomain;
use crisol_orm::Operation;

use crate::{GrantedOperations, SecurityError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrantRow {
    pub id: i64,
    pub name: String,
    pub model: String,
    pub effect: String,
    pub group_id: Option<i64>,
    pub user_id: Option<i64>,
    pub operations: GrantedOperations,
    pub scope: String,
    pub related_field: Option<String>,
    pub domain: Option<StoredDomain>,
}

impl GrantRow {
    pub(crate) const EVERY_MODEL: &'static str = "*";
    pub(crate) const ALLOW: &'static str = "allow";
    pub const RESTRICT: &'static str = "restrict";
    pub const DENY: &'static str = "deny";
    pub(crate) const EFFECTS: [&'static str; 3] = [Self::ALLOW, Self::RESTRICT, Self::DENY];
    pub(crate) const SCOPES: [&'static str; 4] = ["all", "company", "own", "related"];
    pub(crate) const ALL_SCOPE: &'static str = "all";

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
        self.effect == Self::DENY
            && self.scope == Self::ALL_SCOPE
            && self.restricting_domain().is_none()
    }
}
