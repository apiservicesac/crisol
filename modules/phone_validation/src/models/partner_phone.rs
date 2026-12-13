use crisol_macros::{extend, methods};
use crisol_module_base::models::Partner;
use crisol_orm::{ComputeArguments, Environment, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use crate::models::MailThreadPhone;
use crate::services::{PhoneCountries, PhoneFormat, PhoneNumbers};

#[extend(model = Partner::NAME, inherit = MailThreadPhone::NAME)]
pub struct PartnerPhone {}

#[methods]
impl PartnerPhone {
    pub const ONCHANGE_FIELDS: [&'static str; 2] = ["phone", "country_id"];
    pub const ONCHANGE_METHOD: &'static str = "onchange_phone_validation";

    #[api(private)]
    async fn onchange_phone_validation(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let values = ComputeArguments::values(&arguments).clone();
        let Some(phone) = values
            .get("phone")
            .and_then(Json::as_str)
            .filter(|phone| !phone.trim().is_empty())
        else {
            return Ok(json!({}));
        };
        let country = PhoneCountries::of_records(environment, std::slice::from_ref(&values))
            .await?
            .pop()
            .unwrap_or_default();
        Ok(
            match PhoneNumbers::format(phone, &country, PhoneFormat::International) {
                Ok(formatted) if formatted != phone => json!({ "phone": formatted }),
                _ => json!({}),
            },
        )
    }
}
