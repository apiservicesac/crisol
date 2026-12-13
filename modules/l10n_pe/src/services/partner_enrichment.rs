use crisol_core::{Domain, ExternalIdentifier};
use crisol_module_base::models::{Country, CountryState, Partner};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::{Map, Value as Json, json};

use super::{TaxpayerLookup, TaxpayerRecord};
use crate::models::{CountryStateUbigeo, PartnerTaxpayer};

pub struct PartnerEnrichment;

impl PartnerEnrichment {
    pub const PERU: ExternalIdentifier = ExternalIdentifier::from_static("base.pe");

    pub async fn values(environment: &mut Environment, text: &str) -> Result<Json, OrmError> {
        let record = TaxpayerLookup::find(environment, text).await?;
        let (number, is_ruc) = TaxpayerLookup::number(text).unwrap_or_default();
        let mut values = Map::new();
        values.insert(Partner::FIELD_VAT.into(), Json::String(number));
        values.insert(
            Partner::FIELD_COMPANY_TYPE.into(),
            Json::from(if is_ruc { "company" } else { "person" }),
        );
        values.insert(Partner::FIELD_IS_COMPANY.into(), Json::Bool(is_ruc));
        if let Some(name) = &record.name {
            values.insert(Partner::FIELD_NAME.into(), Json::String(name.clone()));
        }
        if let Some(address) = &record.address {
            values.insert(Partner::FIELD_STREET.into(), Json::String(address.clone()));
        }
        if let Some(ubigeo) = &record.ubigeo {
            values.insert(Partner::FIELD_ZIP.into(), Json::String(ubigeo.clone()));
        }
        if is_ruc {
            values.insert(
                PartnerTaxpayer::FIELD_L10N_PE_TAXPAYER_STATE.into(),
                Self::optional(&record.status),
            );
            values.insert(
                PartnerTaxpayer::FIELD_L10N_PE_DOMICILE_CONDITION.into(),
                Self::optional(&record.condition),
            );
        }
        let peru = environment.reference(&Self::PERU).await?;
        values.insert(
            Partner::FIELD_COUNTRY_ID.into(),
            Self::link(environment, Country::NAME, peru).await?,
        );
        if let Some(state) = Self::state(environment, &record, peru).await? {
            values.insert(Partner::FIELD_STATE_ID.into(), state);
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
        let domain = Domain::equal(CountryState::FIELD_COUNTRY_ID, json!(peru)).and(Domain::equal(
            CountryStateUbigeo::FIELD_L10N_PE_UBIGEO,
            json!(department),
        ));
        let found = environment
            .as_superuser(async |environment| {
                environment
                    .search(CountryState::NAME, &domain, &SearchOptions::new().limit(1))
                    .await
            })
            .await;
        match found?.ids().first() {
            Some(state_id) => Ok(Some(
                Self::link(environment, CountryState::NAME, *state_id).await?,
            )),
            None => Ok(None),
        }
    }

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
