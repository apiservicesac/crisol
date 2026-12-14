use crisol_core::typed::Many2one;
use crisol_macros::{extend, methods};
use crisol_module_base::models::Partner;
use crisol_orm::{ComputeArguments, Environment, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use super::City;
use crate::services::{CountryStreetFormats, StreetFormat, StreetParts};

#[extend(model = Partner::NAME)]
pub struct PartnerAddressExtended {
    #[field(
        string = "Street Name",
        compute = "compute_street_parts",
        store,
        readonly = false,
        depends = ["street", "country_id"]
    )]
    pub street_name: Option<String>,
    #[field(
        string = "House",
        compute = "compute_street_number",
        store,
        readonly = false,
        depends = ["street", "country_id"]
    )]
    pub street_number: Option<String>,
    #[field(
        string = "Door",
        compute = "compute_street_number2",
        store,
        readonly = false,
        depends = ["street", "country_id"]
    )]
    pub street_number2: Option<String>,
    #[field(string = "City ID", on_delete = "set_null")]
    pub city_id: Option<Many2one<City>>,
}

#[methods]
impl PartnerAddressExtended {
    pub const STREET_FIELDS: [&'static str; 3] = ["street_name", "street_number", "street_number2"];
    pub const STREET_METHOD: &'static str = "onchange_street_parts";
    pub const CITY_FIELDS: [&'static str; 1] = ["city_id"];
    pub const CITY_METHOD: &'static str = "onchange_city_id";

    #[api(private)]
    async fn compute_street_parts(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        Self::parts(environment, &arguments, |parts| parts.name).await
    }

    #[api(private)]
    async fn compute_street_number(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        Self::parts(environment, &arguments, |parts| parts.number).await
    }

    #[api(private)]
    async fn compute_street_number2(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        Self::parts(environment, &arguments, |parts| parts.number2).await
    }

    async fn parts(
        environment: &mut Environment,
        arguments: &Json,
        pick: fn(StreetParts) -> String,
    ) -> Result<Json, OrmError> {
        let rows = ComputeArguments::records(arguments);
        let country_ids: Vec<i64> = rows
            .iter()
            .filter_map(|row| row.get("country_id").and_then(Json::as_i64))
            .collect();
        let formats = CountryStreetFormats::of(environment, &country_ids).await?;
        Ok(Json::Array(
            rows.iter()
                .map(|row| {
                    let street = row.get("street").and_then(Json::as_str).unwrap_or_default();
                    let format = row
                        .get("country_id")
                        .and_then(Json::as_i64)
                        .and_then(|country| formats.get(&country))
                        .map_or(StreetFormat::DEFAULT, String::as_str);
                    let value = pick(StreetFormat::parse(street, format));
                    if value.is_empty() {
                        Json::Bool(false)
                    } else {
                        Json::String(value)
                    }
                })
                .collect(),
        ))
    }

    #[api(private)]
    async fn onchange_street_parts(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let values = ComputeArguments::values(&arguments);
        let text = |field: &str| {
            values
                .get(field)
                .and_then(Json::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        let format = CountryStreetFormats::format(
            environment,
            values.get("country_id").and_then(Json::as_i64),
        )
        .await?;
        let parts = StreetParts {
            name: text("street_name"),
            number: text("street_number"),
            number2: text("street_number2"),
        };
        Ok(json!({ "street": StreetFormat::compose(&format, &parts) }))
    }

    #[api(private)]
    async fn onchange_city_id(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let values = ComputeArguments::values(&arguments);
        let Some(city_id) = values.get("city_id").and_then(Json::as_i64) else {
            return Ok(json!({}));
        };
        let rows = environment
            .browse(City::NAME, vec![city_id])
            .read(environment, &["name", "zipcode", "country_id", "state_id"])
            .await?;
        let Some(city) = rows.first() else {
            return Ok(json!({}));
        };
        Ok(json!({
            "city": city.get("name").map(crisol_core::Value::to_json),
            "zip": city.get("zipcode").map(crisol_core::Value::to_json),
            "country_id": city.get("country_id").map(crisol_core::Value::to_json),
            "state_id": city.get("state_id").map(crisol_core::Value::to_json),
        }))
    }
}
