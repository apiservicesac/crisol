use std::collections::HashMap;

use crisol_core::Value;
use crisol_module_base::models::Country;
use crisol_orm::{Environment, OrmError};

use super::StreetFormat;

pub struct CountryStreetFormats;

impl CountryStreetFormats {
    pub async fn of(
        environment: &mut Environment,
        country_ids: &[i64],
    ) -> Result<HashMap<i64, String>, OrmError> {
        if country_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Country::NAME, country_ids.to_vec())
                    .read(environment, &["street_format"])
                    .await
            })
            .await?;
        Ok(rows
            .iter()
            .filter_map(|row| {
                let id = row.get("id").and_then(Value::as_integer)?;
                let format = row
                    .get("street_format")
                    .and_then(Value::as_text)
                    .filter(|format| !format.trim().is_empty())
                    .unwrap_or(StreetFormat::DEFAULT);
                Some((id, format.to_owned()))
            })
            .collect())
    }

    pub async fn format(
        environment: &mut Environment,
        country_id: Option<i64>,
    ) -> Result<String, OrmError> {
        let Some(country_id) = country_id else {
            return Ok(StreetFormat::DEFAULT.to_owned());
        };
        Ok(Self::of(environment, &[country_id])
            .await?
            .remove(&country_id)
            .unwrap_or_else(|| StreetFormat::DEFAULT.to_owned()))
    }
}
