use crisol_core::Value;
use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use crisol_module_base::services::ActionResponse;

use crate::services::BlacklistEntries;

#[model(
    name = "mail.blacklist.remove",
    description = "Remove email from blacklist wizard",
    transient
)]
pub struct BlacklistRemove {
    pub id: i64,
    #[field(string = "Email", required, readonly)]
    pub email: String,
    #[field(string = "Reason")]
    pub reason: Option<String>,
}

#[methods]
impl BlacklistRemove {
    #[api(
        write,
        description = "Remove the address from the blacklist, keeping the reason"
    )]
    async fn action_unblacklist_apply(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        for wizard in records.read(environment, &["email", "reason"]).await? {
            let email = wizard
                .get("email")
                .and_then(Value::as_text)
                .unwrap_or_default()
                .to_owned();
            let reason = wizard
                .get("reason")
                .and_then(Value::as_text)
                .map(str::to_owned);
            BlacklistEntries::remove(environment, &email, reason.as_deref()).await?;
        }
        Ok(ActionResponse::CloseWindow.into())
    }
}
