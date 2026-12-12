use crisol_core::BoxFuture;
use crisol_orm::{Environment, MethodHandler, NamedPermission, NextMethod, OrmError, RecordSet};

pub(crate) struct PartnerReview;

impl PartnerReview {
    pub(crate) const METHOD: &'static str = "action_review";
    pub(crate) const PERMISSION: NamedPermission =
        NamedPermission::from_static("res.partner.review");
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
