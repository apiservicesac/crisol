use std::collections::HashMap;

use crisol_core::{FieldValues, Value};
use crisol_orm::{Environment, OrmError};
use serde_json::Value as Json;

use super::PhoneCountry;

/// The countries phone numbers of records are read for (Odoo's
/// `_phone_get_country`): the record's own country, else the current
/// company's.
pub struct PhoneCountries;

impl PhoneCountries {
    pub const COUNTRY_MODEL: &'static str = "res.country";
    pub const COMPANY_MODEL: &'static str = "res.company";

    /// The country of each id, read as the superuser.
    pub async fn of_ids(
        environment: &mut Environment,
        country_ids: &[i64],
    ) -> Result<HashMap<i64, PhoneCountry>, OrmError> {
        if country_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Self::COUNTRY_MODEL, country_ids.to_vec())
                    .read(environment, &["id", "code", "phone_code"])
                    .await
            })
            .await;
        Ok(rows?.iter().filter_map(Self::country).collect())
    }

    /// The current company's country, when it has one.
    pub async fn of_company(
        environment: &mut Environment,
    ) -> Result<Option<PhoneCountry>, OrmError> {
        let Some(company_id) = environment.context().company_id() else {
            return Ok(None);
        };
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Self::COMPANY_MODEL, vec![company_id])
                    .read(environment, &["country_id"])
                    .await
            })
            .await;
        let country_id = rows?
            .first()
            .and_then(|row| row.get("country_id"))
            .and_then(Value::as_integer);
        let Some(country_id) = country_id else {
            return Ok(None);
        };
        Ok(Self::of_ids(environment, &[country_id])
            .await?
            .remove(&country_id))
    }

    /// The country of each record (`country_id` in the API's JSON form),
    /// else the company's; an empty country when neither has one.
    pub async fn of_records(
        environment: &mut Environment,
        records: &[Json],
    ) -> Result<Vec<PhoneCountry>, OrmError> {
        let ids: Vec<i64> = records
            .iter()
            .filter_map(Self::country_id)
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        let countries = Self::of_ids(environment, &ids).await?;
        let company = Self::of_company(environment).await?.unwrap_or_default();
        Ok(records
            .iter()
            .map(|record| {
                Self::country_id(record)
                    .and_then(|country_id| countries.get(&country_id).cloned())
                    .unwrap_or_else(|| company.clone())
            })
            .collect())
    }

    fn country_id(record: &Json) -> Option<i64> {
        match record.get("country_id") {
            Some(Json::Array(pair)) => pair.first().and_then(Json::as_i64),
            Some(value) => value.as_i64(),
            None => None,
        }
    }

    fn country(row: &FieldValues) -> Option<(i64, PhoneCountry)> {
        let id = row.get("id").and_then(Value::as_integer)?;
        let code = row.get("code").and_then(Value::as_text).unwrap_or_default();
        let phone_code = row
            .get("phone_code")
            .and_then(Value::as_integer)
            .and_then(|code| u16::try_from(code).ok());
        Some((id, PhoneCountry::new(code, phone_code)))
    }
}
