use serde::Serialize;

use crate::GrantVerdict;

/// Why a user may or may not do an operation on a model or a record:
/// the decision, its reason and every grant of the model with its verdict.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AccessExplanation {
    pub user_id: i64,
    pub model: String,
    pub operation: String,
    pub record_id: Option<i64>,
    /// `allowed` or `denied`.
    pub decision: String,
    /// `granted`, `no_grant`, `prohibited`, `outside_scope` or `company`.
    pub reason: String,
    /// The grants that decided: those giving access, or those refusing it.
    pub deciding_grant_ids: Vec<i64>,
    pub grants: Vec<GrantVerdict>,
    /// Restricted fields of the model for the user, `(field, level)`.
    pub fields: Vec<(String, String)>,
}
