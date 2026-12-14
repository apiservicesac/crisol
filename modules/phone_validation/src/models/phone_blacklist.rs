use crisol_core::Value;
use crisol_macros::{methods, model};
use crisol_module_base::services::{ActionResponse, WindowResponse};
use crisol_module_mail::models::MailThread;
use crisol_orm::{ComputeArguments, Environment, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use super::PhoneBlacklistRemove;
use crate::services::PhoneBlacklistEntries;

#[model(
    name = "phone.blacklist",
    description = "Phone Blacklist",
    order = "id desc",
    rec_name = "number",
    unique = "number",
    inherit = MailThread::NAME
)]
pub struct PhoneBlacklist {
    pub id: i64,
    #[field(
        string = "Phone Number",
        help = "Number should be E164 formatted",
        required,
        index
    )]
    pub number: String,
    #[field(string = "Active", default = true)]
    pub active: bool,
}

#[methods]
impl PhoneBlacklist {
    pub const ONCHANGE_FIELDS: [&'static str; 1] = ["number"];
    pub const ONCHANGE_METHOD: &'static str = "onchange_number";

    #[api(
        read,
        description = "Open the dialog that takes the number off the blacklist"
    )]
    async fn action_unblacklist(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        let rows = records.read(environment, &["number"]).await?;
        let number = rows
            .first()
            .and_then(|row| row.get("number"))
            .and_then(Value::as_text)
            .map(str::to_owned);
        Ok(ActionResponse::from(
            WindowResponse::dialog(PhoneBlacklistRemove::NAME)
                .context(json!({ "default_phone": number })),
        )
        .into())
    }

    #[api(private)]
    async fn onchange_number(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let typed = ComputeArguments::values(&arguments)
            .get("number")
            .and_then(Json::as_str)
            .unwrap_or_default()
            .to_owned();
        if typed.trim().is_empty() {
            return Ok(json!({}));
        }
        Ok(
            match PhoneBlacklistEntries::sanitized(environment, &typed).await? {
                Some(sanitized) if sanitized != typed => json!({ "number": sanitized }),
                _ => json!({}),
            },
        )
    }
}
