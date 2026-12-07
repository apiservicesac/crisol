use crisol_macros::{extend, methods};
use crisol_orm::{ComputeArguments, Environment, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use crate::services::{PhoneCountries, PhoneFormat, PhoneNumbers};

/// Contacts keep their phone sanitized and get it written in the
/// international format when it changes in a form (Odoo's
/// `res.partner._onchange_phone_validation`).
#[extend(model = "res.partner", inherit = "mail.thread.phone")]
pub struct PartnerPhone {}

#[methods]
impl PartnerPhone {
    pub const ONCHANGE_FIELDS: [&'static str; 2] = ["phone", "country_id"];
    pub const ONCHANGE_METHOD: &'static str = "onchange_phone_validation";

    /// The phone in the international format of its country, left as typed
    /// when it cannot be read.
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
