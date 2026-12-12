use serde::Serialize;

use crate::{GrantEffect, GrantScope, GrantedOperations};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GrantVerdict {
    pub id: i64,
    pub name: String,
    pub effect: GrantEffect,
    pub group_id: Option<i64>,
    pub user_id: Option<i64>,
    pub operations: GrantedOperations,
    pub scope: GrantScope,
    pub domain: Option<String>,
    pub applies: bool,
    pub covers: bool,
    pub matches: Option<bool>,
}
