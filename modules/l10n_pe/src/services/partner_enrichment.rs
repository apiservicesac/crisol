use crisol_module_base::services::XmlReferences;
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::{Map, Value as Json, json};

use super::{TaxpayerLookup, TaxpayerRecord};

/// The values a contact form takes from a RUC or DNI lookup (Odoo's partner
/// autocomplete, filled from SUNAT/RENIEC): name, tax ID, company or person,
/// address with its department from the ubigeo, Peru, and SUNAT's status
/// and domicile condition. In the API's response encoding.
pub struct PartnerEnrichment;

impl PartnerEnrichment {
    pub const PERU: &'static str = "base.pe";
    pub const STATE_MODEL: &'static str = "res.country.state";

    pub async fn values(environment: &mut Environment, text: &str) -> Result<Json, OrmError> {
        let record = TaxpayerLookup::find(environment, text).await?;
        let (number, is_ruc) = TaxpayerLookup::number(text).unwrap_or_default();
        let mut values = Map::new();
        values.insert("vat".to_owned(), Json::String(number));
        values.insert(
            "company_type".to_owned(),
            Json::from(if is_ruc { "company" } else { "person" }),
        );
        values.insert("is_company".to_owned(), Json::Bool(is_ruc));
        if let Some(name) = &record.name {
            values.insert("name".to_owned(), Json::String(name.clone()));
        }
        if let Some(address) = &record.address {
            values.insert("street".to_owned(), Json::String(address.clone()));
        }
        if let Some(ubigeo) = &record.ubigeo {
            values.insert("zip".to_owned(), Json::String(ubigeo.clone()));
        }
        if is_ruc {
            values.insert(
                "l10n_pe_taxpayer_state".to_owned(),
                Self::optional(&record.status),
            );
            values.insert(
                "l10n_pe_domicile_condition".to_owned(),
                Self::optional(&record.condition),
            );
        }
        let peru = XmlReferences::record_id(environment, Self::PERU).await?;
        values.insert(
            "country_id".to_owned(),
            Self::link(environment, "res.country", peru).await?,
        );
        if let Some(state) = Self::state(environment, &record, peru).await? {
            values.insert("state_id".to_owned(), state);
        }
        Ok(json!({ "values": values }))
    }

    async fn state(
        environment: &mut Environment,
        record: &TaxpayerRecord,
        peru: i64,
    ) -> Result<Option<Json>, OrmError> {
        let Some(department) = record.department() else {
            return Ok(None);
        };
        let domain = crisol_core::DomainParser::parse(&json!([
            ["country_id", "=", peru],
            ["l10n_pe_ubigeo", "=", department]
        ]))?;
        let found = environment
            .as_superuser(async |environment| {
                environment
                    .search(Self::STATE_MODEL, &domain, &SearchOptions::new().limit(1))
                    .await
            })
            .await;
        match found?.ids().first() {
            Some(state_id) => Ok(Some(
                Self::link(environment, Self::STATE_MODEL, *state_id).await?,
            )),
            None => Ok(None),
        }
    }

    /// A many2one value as the API reads it: `[id, "name"]`.
    async fn link(environment: &mut Environment, model: &str, id: i64) -> Result<Json, OrmError> {
        let names = environment
            .as_superuser(async |environment| environment.display_names(model, &[id]).await)
            .await;
        let name = names?.remove(&id).unwrap_or_default();
        Ok(json!([id, name]))
    }

    fn optional(text: &Option<String>) -> Json {
        text.as_ref()
            .map_or(Json::Bool(false), |text| Json::String(text.clone()))
    }
}
