use crisol_macros::{methods, model};
use crisol_module_mail::models::MailThread;
use crisol_orm::{ComputeArguments, Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use super::PhoneMobileSearch;
use crate::services::{PhoneCountries, PhoneNumbers};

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
}

#[methods]
impl MailThreadPhone {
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
