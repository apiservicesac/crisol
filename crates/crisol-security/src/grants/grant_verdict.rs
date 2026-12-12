use serde::Serialize;

use crate::GrantedOperations;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GrantVerdict {
    pub id: i64,
    pub name: String,
    pub effect: String,
    pub group_id: Option<i64>,
    pub user_id: Option<i64>,
    pub operations: GrantedOperations,
    pub scope: String,
    pub domain: Option<String>,
    pub applies: bool,
    pub covers: bool,
    pub matches: Option<bool>,
}
