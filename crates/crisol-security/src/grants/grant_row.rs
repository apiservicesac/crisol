use crisol_orm::Operation;

/// A `crisol.grant` as the engine reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrantRow {
    pub id: i64,
    pub name: String,
    pub model: String,
    pub effect: String,
    pub group_id: Option<i64>,
    pub user_id: Option<i64>,
    pub operations: Vec<String>,
    pub scope: String,
    pub related_field: Option<String>,
    pub domain: Option<String>,
}

impl GrantRow {
    pub(crate) const ALLOW: &'static str = "allow";
    pub const RESTRICT: &'static str = "restrict";
    pub const DENY: &'static str = "deny";
    pub(crate) const EFFECTS: [&'static str; 3] = [Self::ALLOW, Self::RESTRICT, Self::DENY];
    pub(crate) const SCOPES: [&'static str; 4] = ["all", "company", "own", "related"];
    pub(crate) const ALL_SCOPE: &'static str = "all";

    /// Splits the comma separated operations of a grant.
    pub(crate) fn split_operations(operations: &str) -> Vec<String> {
        operations
            .split(',')
            .map(str::trim)
            .filter(|operation| !operation.is_empty())
            .map(str::to_owned)
            .collect()
    }

    pub fn covers(&self, operation: &str) -> bool {
        self.operations
            .iter()
            .any(|granted| granted == operation || granted == Operation::ALL)
    }

    /// A prohibition of every record: the operation is not allowed at all.
    pub(crate) fn denies_everything(&self) -> bool {
        self.effect == Self::DENY
            && self.scope == Self::ALL_SCOPE
            && self
                .domain
                .as_deref()
                .is_none_or(|domain| domain.trim().is_empty() || domain.trim() == "[]")
    }
}
