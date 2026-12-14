use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use super::MailThread;
use crisol_core::Value;
use crisol_module_base::services::{ActionResponse, WindowResponse};

use crate::services::BlacklistEntries;

#[model(
    name = "mail.blacklist",
    description = "Mail Blacklist",
    order = "id desc",
    rec_name = "email",
    unique = "email",
    inherit = MailThread::NAME
)]
pub struct Blacklist {
    pub id: i64,
    #[field(
        string = "Email Address",
        help = "This field is case insensitive.",
        required,
        index
    )]
    pub email: String,
    #[field(string = "Active", default = true)]
    pub active: bool,
}

#[methods]
impl Blacklist {
    #[api(write, description = "Add an email address to the blacklist")]
    async fn add_email(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let email = arguments
            .get("email")
            .and_then(Json::as_str)
            .unwrap_or_default();
        Ok(json!(BlacklistEntries::add(environment, email).await?))
    }

    #[api(
        read,
        description = "Open the dialog that removes the address with a reason"
    )]
    async fn mail_action_blacklist_remove(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        let rows = records.read(environment, &["email"]).await?;
        let email = rows
            .first()
            .and_then(|row| row.get("email"))
            .and_then(Value::as_text)
            .map(str::to_owned);
        Ok(ActionResponse::from(
            WindowResponse::dialog(super::BlacklistRemove::NAME)
                .context(json!({ "default_email": email })),
        )
        .into())
    }
}
