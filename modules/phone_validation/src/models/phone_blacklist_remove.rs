use crisol_core::Value;
use crisol_macros::{methods, model};
use crisol_module_base::services::ActionResponse;
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use crate::services::PhoneBlacklistEntries;

#[model(
    name = "phone.blacklist.remove",
    description = "Remove phone from blacklist",
    transient
)]
pub struct PhoneBlacklistRemove {
    pub id: i64,
    #[field(string = "Phone Number", required, readonly)]
    pub phone: String,
    #[field(string = "Reason")]
    pub reason: Option<String>,
}

#[methods]
impl PhoneBlacklistRemove {
    #[api(
        write,
        description = "Take the number off the blacklist, keeping the reason"
    )]
    async fn action_unblacklist_apply(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        for wizard in records.read(environment, &["phone", "reason"]).await? {
            let phone = wizard
                .get("phone")
                .and_then(Value::as_text)
                .unwrap_or_default()
                .to_owned();
            let reason = wizard
                .get("reason")
                .and_then(Value::as_text)
                .map(str::to_owned);
            PhoneBlacklistEntries::remove(environment, &phone, reason.as_deref()).await?;
        }
        Ok(ActionResponse::CloseWindow.into())
    }
}
