use crisol_core::BoxFuture;
use crisol_orm::{Environment, MethodHandler, NextMethod, OrmError, RecordSet};

/// `res.partner.action_review`: does nothing but needs the named operation
/// `review`, as `#[api(write, permission = "res.partner.review")]` would.
pub(crate) struct PartnerReview;

impl PartnerReview {
    pub(crate) const METHOD: &'static str = "action_review";
    pub(crate) const PERMISSION: &'static str = "res.partner.review";
}

impl MethodHandler for PartnerReview {
    fn call<'a>(
        &'a self,
        _environment: &'a mut Environment,
        records: RecordSet,
        _arguments: serde_json::Value,
        _next: NextMethod,
    ) -> BoxFuture<'a, Result<serde_json::Value, OrmError>> {
        Box::pin(async move { Ok(serde_json::json!(records.len())) })
    }
}
