use crisol_core::Value;
use crisol_module_phone_validation::services::{PhoneCountries, PhoneCountry, PhoneNumbers};
use crisol_orm::{Environment, OrmError};
use serde_json::{Value as Json, json};

/// Who a record's SMS goes to (Odoo's `_sms_get_recipients_info`): the
/// contact of the record (itself for a contact, else its `partner_id`), the
/// number of the record's number field (`phone` by default), read for the
/// record's country or the company's.
pub struct SmsRecipients;

impl SmsRecipients {
    pub const PARTNER_MODEL: &'static str = "res.partner";
    pub const PARTNER_FIELD: &'static str = "partner_id";
    pub const COUNTRY_FIELD: &'static str = "country_id";
    pub const DEFAULT_NUMBER_FIELD: &'static str = "phone";

    /// The contact an SMS about the record is for.
    pub async fn partner(
        environment: &mut Environment,
        model: &str,
        res_id: i64,
    ) -> Result<Option<i64>, OrmError> {
        if model == Self::PARTNER_MODEL {
            return Ok(Some(res_id));
        }
        let schema = environment.registry().model(model)?.clone();
        let links_partner = schema
            .field(Self::PARTNER_FIELD)
            .ok()
            .and_then(|field| field.kind.comodel())
            == Some(Self::PARTNER_MODEL);
        if !links_partner {
            return Ok(None);
        }
        let row = Self::read(environment, model, res_id, &[Self::PARTNER_FIELD]).await?;
        Ok(row.get(Self::PARTNER_FIELD).and_then(Value::as_integer))
    }

    /// The composer's "To": the contact's name, else the record's.
    pub async fn description(
        environment: &mut Environment,
        composer: &Json,
    ) -> Result<Json, OrmError> {
        let Some((model, res_id)) = Self::document(composer) else {
            return Ok(Json::Bool(false));
        };
        let (name_model, name_id) = match Self::partner(environment, &model, res_id).await? {
            Some(partner_id) => (Self::PARTNER_MODEL.to_owned(), partner_id),
            None => (model, res_id),
        };
        let names = environment
            .as_superuser(async |environment| {
                environment.display_names(&name_model, &[name_id]).await
            })
            .await;
        Ok(names?
            .remove(&name_id)
            .map_or(Json::Bool(false), Json::String))
    }

    /// The number of the record's number field, as written.
    pub async fn number(environment: &mut Environment, composer: &Json) -> Result<Json, OrmError> {
        let Some((model, res_id)) = Self::document(composer) else {
            return Ok(Json::Bool(false));
        };
        let field = Self::number_field(composer);
        if environment.registry().model(&model)?.field(&field).is_err() {
            return Ok(Json::Bool(false));
        }
        let row = Self::read(environment, &model, res_id, &[field.as_str()]).await?;
        Ok(row
            .get(&field)
            .and_then(Value::as_text)
            .map_or(Json::Bool(false), |number| Json::String(number.to_owned())))
    }

    /// Whether the composer's number can be read for the record's country.
    pub async fn valid(environment: &mut Environment, composer: &Json) -> Result<bool, OrmError> {
        let Some(number) = composer
            .get("recipient_single_number_itf")
            .and_then(Json::as_str)
            .filter(|number| !number.trim().is_empty())
        else {
            return Ok(false);
        };
        let country = match Self::document(composer) {
            Some((model, res_id)) => Self::country(environment, &model, res_id).await?,
            None => PhoneCountries::of_company(environment)
                .await?
                .unwrap_or_default(),
        };
        Ok(PhoneNumbers::sanitize(number, &country).is_some())
    }

    /// The country the record's numbers are read for: its own, else the
    /// company's.
    pub async fn country(
        environment: &mut Environment,
        model: &str,
        res_id: i64,
    ) -> Result<PhoneCountry, OrmError> {
        let has_country = environment
            .registry()
            .model(model)?
            .field(Self::COUNTRY_FIELD)
            .is_ok();
        let country_id = if has_country {
            let row = Self::read(environment, model, res_id, &[Self::COUNTRY_FIELD]).await?;
            row.get(Self::COUNTRY_FIELD).and_then(Value::as_integer)
        } else {
            None
        };
        let record = json!({ Self::COUNTRY_FIELD: country_id });
        Ok(PhoneCountries::of_records(environment, &[record])
            .await?
            .pop()
            .unwrap_or_default())
    }

    /// The record a composer is about (`res_model`, `res_id`).
    pub fn document(composer: &Json) -> Option<(String, i64)> {
        let model = composer.get("res_model").and_then(Json::as_str)?;
        let res_id = composer.get("res_id").and_then(Json::as_i64)?;
        (!model.is_empty() && res_id > 0).then(|| (model.to_owned(), res_id))
    }

    pub fn number_field(composer: &Json) -> String {
        composer
            .get("number_field_name")
            .and_then(Json::as_str)
            .filter(|field| !field.is_empty())
            .unwrap_or(Self::DEFAULT_NUMBER_FIELD)
            .to_owned()
    }

    async fn read(
        environment: &mut Environment,
        model: &str,
        res_id: i64,
        fields: &[&str],
    ) -> Result<crisol_core::FieldValues, OrmError> {
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(model, vec![res_id])
                    .read(environment, fields)
                    .await
            })
            .await;
        Ok(rows?.into_iter().next().unwrap_or_default())
    }
}
