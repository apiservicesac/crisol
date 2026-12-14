use crisol_core::Value;
use crisol_macros::{methods, model};
use crisol_orm::{ComputeArguments, Environment, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use super::{BlacklistRemove, MailThread};
use crisol_module_base::services::{ActionResponse, WindowResponse};

use crate::services::{BlacklistEntries, EmailNormalizer};

#[model(
    name = "mail.thread.blacklist",
    description = "Mail Blacklist mixin",
    abstract_model,
    inherit = MailThread::NAME
)]
pub struct ThreadBlacklist {
    pub id: i64,
    #[field(
        string = "Normalized Email",
        help = "This field is used to search on email address as the primary email field can contain more than strictly an email address.",
        compute = "compute_email_normalized",
        store,
        depends = ["email"],
        index
    )]
    pub email_normalized: Option<String>,
    #[field(
        string = "Blacklist",
        help = "If the email address is on the blacklist, the contact won't receive mass mailing anymore, from any list",
        compute = "compute_is_blacklisted",
        depends = ["email_normalized"]
    )]
    pub is_blacklisted: bool,
}

#[methods]
impl ThreadBlacklist {
    #[api(private)]
    async fn compute_email_normalized(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = (environment, records);
        Ok(Json::Array(
            ComputeArguments::records(&arguments)
                .iter()
                .map(|record| {
                    record
                        .get("email")
                        .and_then(Json::as_str)
                        .and_then(EmailNormalizer::normalize)
                        .map_or(Json::Bool(false), Json::String)
                })
                .collect(),
        ))
    }

    #[api(private)]
    async fn compute_is_blacklisted(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let rows = ComputeArguments::records(&arguments);
        let emails: Vec<String> = rows
            .iter()
            .filter_map(|row| {
                row.get("email_normalized")
                    .and_then(Json::as_str)
                    .map(str::to_owned)
            })
            .collect();
        let blacklisted = BlacklistEntries::blacklisted(environment, &emails).await?;
        Ok(Json::Array(
            rows.iter()
                .map(|row| {
                    Json::Bool(
                        row.get("email_normalized")
                            .and_then(Json::as_str)
                            .is_some_and(|email| blacklisted.contains(email)),
                    )
                })
                .collect(),
        ))
    }

    #[api(
        read,
        description = "Open the dialog that takes the record's address off the blacklist"
    )]
    async fn mail_action_blacklist_remove(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        let rows = records.read(environment, &["email_normalized"]).await?;
        let email = rows
            .first()
            .and_then(|row| row.get("email_normalized"))
            .and_then(Value::as_text)
            .map(str::to_owned);
        Ok(ActionResponse::from(
            WindowResponse::dialog(BlacklistRemove::NAME)
                .context(json!({ "default_email": email })),
        )
        .into())
    }
}
