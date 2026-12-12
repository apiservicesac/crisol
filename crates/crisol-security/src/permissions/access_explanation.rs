use crisol_orm::Operation;
use serde::Serialize;

use crate::GrantVerdict;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AccessExplanation {
    pub user_id: i64,
    pub model: String,
    pub operation: Operation,
    pub record_id: Option<i64>,
    pub decision: String,
    pub reason: String,
    pub deciding_grant_ids: Vec<i64>,
    pub grants: Vec<GrantVerdict>,
    pub fields: Vec<(String, String)>,
}
