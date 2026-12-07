use serde::Serialize;

/// How one grant of the model weighs in an explanation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GrantVerdict {
    pub id: i64,
    pub name: String,
    pub effect: String,
    pub group_id: Option<i64>,
    pub user_id: Option<i64>,
    pub operations: Vec<String>,
    pub scope: String,
    pub domain: Option<String>,
    /// The grant is the user's, one of their groups' or everyone's.
    pub applies: bool,
    /// The grant names the operation (or `*`).
    pub covers: bool,
    /// The record is in the grant's scope and domain; `None` without record.
    pub matches: Option<bool>,
}
