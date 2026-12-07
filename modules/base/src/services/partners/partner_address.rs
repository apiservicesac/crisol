use std::collections::HashMap;

use crisol_core::{FieldValues, Value};
use crisol_orm::{Environment, OrmError, RecordSet};

use crate::services::AddressLayout;

/// Lays out the postal address of contacts as their country writes it
/// (Odoo's `_display_address`), with three reads whatever the number of
/// contacts: the contacts, their states and their countries.
pub struct PartnerAddress;

impl PartnerAddress {
    pub const STATE_MODEL: &'static str = "res.country.state";
    pub const COUNTRY_MODEL: &'static str = "res.country";
    pub const PARTNER_FIELDS: [&'static str; 7] = [
        "street",
        "street2",
        "zip",
        "city",
        "state_id",
        "country_id",
        "commercial_company_name",
    ];

    /// `{ "<id>": "<address>" }` for every record.
    pub async fn display(
        environment: &mut Environment,
        records: &RecordSet,
    ) -> Result<serde_json::Value, OrmError> {
        let partners = records.read(environment, &Self::PARTNER_FIELDS).await?;
        let states = Self::linked(
            environment,
            Self::STATE_MODEL,
            &partners,
            "state_id",
            &["code", "name"],
        )
        .await?;
        let countries = Self::linked(
            environment,
            Self::COUNTRY_MODEL,
            &partners,
            "country_id",
            &["code", "name", "address_format"],
        )
        .await?;
        let mut addresses = serde_json::Map::new();
        for partner in &partners {
            let id = partner
                .get("id")
                .and_then(Value::as_integer)
                .unwrap_or_default();
            let state = Self::link(partner, "state_id").and_then(|id| states.get(&id));
            let country = Self::link(partner, "country_id").and_then(|id| countries.get(&id));
            let layout = AddressLayout::new(
                country.and_then(|country| Self::text(country, "address_format")),
            );
            let mut values: HashMap<&str, &str> = HashMap::new();
            for field in ["street", "street2", "zip", "city"] {
                values.insert(field, Self::text(partner, field).unwrap_or_default());
            }
            values.insert(
                "state_code",
                state
                    .and_then(|state| Self::text(state, "code"))
                    .unwrap_or_default(),
            );
            values.insert(
                "state_name",
                state
                    .and_then(|state| Self::text(state, "name"))
                    .unwrap_or_default(),
            );
            values.insert(
                "country_code",
                country
                    .and_then(|country| Self::text(country, "code"))
                    .unwrap_or_default(),
            );
            values.insert(
                "country_name",
                country
                    .and_then(|country| Self::text(country, "name"))
                    .unwrap_or_default(),
            );
            values.insert(
                "company_name",
                Self::text(partner, "commercial_company_name").unwrap_or_default(),
            );
            addresses.insert(
                id.to_string(),
                serde_json::Value::from(layout.render(&values)),
            );
        }
        Ok(serde_json::Value::Object(addresses))
    }

    async fn linked(
        environment: &mut Environment,
        model: &str,
        partners: &[FieldValues],
        link_field: &str,
        field_names: &[&str],
    ) -> Result<HashMap<i64, FieldValues>, OrmError> {
        let mut ids: Vec<i64> = partners
            .iter()
            .filter_map(|partner| Self::link(partner, link_field))
            .collect();
        ids.sort_unstable();
        ids.dedup();
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        let rows = environment
            .browse(model, ids)
            .read(environment, field_names)
            .await?;
        Ok(rows
            .into_iter()
            .filter_map(|row| {
                row.get("id")
                    .and_then(Value::as_integer)
                    .map(|id| (id, row))
            })
            .collect())
    }

    fn link(record: &FieldValues, field: &str) -> Option<i64> {
        record.get(field).and_then(Value::as_integer)
    }

    fn text<'a>(record: &'a FieldValues, field: &str) -> Option<&'a str> {
        record.get(field).and_then(Value::as_text)
    }
}
