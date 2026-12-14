use crisol_macros::{methods, model};
use crisol_module_base::services::{ActionResponse, WindowResponse};
use crisol_module_mail::models::MailThread;
use crisol_orm::{ComputeArguments, Environment, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use super::PhoneBlacklistRemove;
use super::PhoneMobileSearch;
use crate::services::{PhoneBlacklistEntries, PhoneCountries, PhoneNumbers};

#[model(
    name = "mail.thread.phone",
    description = "Phone Blacklist Mixin",
    abstract_model,
    inherit = MailThread::NAME
)]
pub struct MailThreadPhone {
    pub id: i64,
    #[field(
        string = "Sanitized Number",
        help = "Field used to store sanitized phone number. Helps speeding up searches and comparisons.",
        compute = "compute_phone_sanitized",
        store,
        depends = ["phone", "country_id"],
        index
    )]
    pub phone_sanitized: Option<String>,
    #[field(
        string = "Phone Number",
        compute = PhoneMobileSearch,
        search = PhoneMobileSearch,
        depends = ["id"]
    )]
    pub phone_mobile_search: Option<String>,
    #[field(
        string = "Blacklisted Phone",
        help = "Indicates if a blacklisted sanitized phone number is a phone number. Helps distinguish which number is blacklisted when there is a mobile and phone field on the model.",
        compute = "compute_phone_sanitized_blacklisted",
        depends = ["phone_sanitized"]
    )]
    pub phone_sanitized_blacklisted: bool,
}

#[methods]
impl MailThreadPhone {
    #[api(private)]
    async fn compute_phone_sanitized_blacklisted(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let rows = ComputeArguments::records(&arguments);
        let numbers: Vec<String> = rows
            .iter()
            .filter_map(|row| {
                row.get("phone_sanitized")
                    .and_then(Json::as_str)
                    .map(str::to_owned)
            })
            .collect();
        let blacklisted = PhoneBlacklistEntries::blacklisted(environment, &numbers).await?;
        Ok(Json::Array(
            rows.iter()
                .map(|row| {
                    Json::Bool(
                        row.get("phone_sanitized")
                            .and_then(Json::as_str)
                            .is_some_and(|number| blacklisted.contains(number)),
                    )
                })
                .collect(),
        ))
    }

    #[api(
        read,
        description = "Open the dialog that takes the record's phone off the blacklist"
    )]
    async fn phone_action_blacklist_remove(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        let rows = records.read(environment, &["phone_sanitized"]).await?;
        let phone = rows
            .first()
            .and_then(|row| row.get("phone_sanitized"))
            .and_then(crisol_core::Value::as_text)
            .map(str::to_owned);
        Ok(ActionResponse::from(
            WindowResponse::dialog(PhoneBlacklistRemove::NAME)
                .context(json!({ "default_phone": phone })),
        )
        .into())
    }

    #[api(private)]
    async fn compute_phone_sanitized(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let rows = ComputeArguments::records(&arguments).to_vec();
        let countries = PhoneCountries::of_records(environment, &rows).await?;
        Ok(Json::Array(
            rows.iter()
                .zip(countries)
                .map(|(row, country)| {
                    row.get("phone")
                        .and_then(Json::as_str)
                        .and_then(|phone| PhoneNumbers::sanitize(phone, &country))
                        .map_or(Json::Bool(false), Json::String)
                })
                .collect(),
        ))
    }
}
