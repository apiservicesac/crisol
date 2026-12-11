use crisol_core::{Domain, DomainOperator};
use crisol_orm::{ComputeArguments, Environment, OrmError, SearchOptions};
use serde_json::Value as Json;

use crate::models::Partner;

pub struct PartnerDuplicates;

impl PartnerDuplicates {
    pub async fn same_vat(
        environment: &mut Environment,
        arguments: &Json,
    ) -> Result<Json, OrmError> {
        let mut answer = Vec::new();
        for record in ComputeArguments::records(arguments) {
            let vat = record["vat"].as_str().filter(|vat| vat.chars().count() > 1);
            let found = match vat {
                Some(vat) if !Self::has_parent(record) => {
                    let mut domain = Domain::equal("vat", vat.into());
                    if let Some(country) = record["country_id"].as_i64() {
                        domain = domain.and(Self::own_or_none("country_id", country));
                    }
                    Self::first(environment, domain, record).await?
                }
                _ => Json::Bool(false),
            };
            answer.push(found);
        }
        Ok(Json::Array(answer))
    }

    pub async fn same_company_registry(
        environment: &mut Environment,
        arguments: &Json,
    ) -> Result<Json, OrmError> {
        let mut answer = Vec::new();
        for record in ComputeArguments::records(arguments) {
            let registry = record["company_registry"]
                .as_str()
                .filter(|registry| !registry.is_empty());
            let found = match registry {
                Some(registry) if !Self::has_parent(record) => {
                    let domain = Domain::equal("company_registry", registry.into());
                    Self::first(environment, domain, record).await?
                }
                _ => Json::Bool(false),
            };
            answer.push(found);
        }
        Ok(Json::Array(answer))
    }

    fn has_parent(record: &Json) -> bool {
        record["parent_id"].as_i64().is_some()
    }

    fn own_or_none(field_name: &str, id: i64) -> Domain {
        Domain::is_in(field_name, serde_json::json!([id, false]))
    }

    async fn first(
        environment: &mut Environment,
        domain: Domain,
        record: &Json,
    ) -> Result<Json, OrmError> {
        let mut domain = domain;
        if let Some(company) = record["company_id"].as_i64() {
            domain = domain.and(Self::own_or_none("company_id", company));
        }
        if let Some(id) = record["id"].as_i64() {
            for field_name in ["id", "parent_id", "commercial_partner_id"] {
                domain = domain.and(Domain::condition(
                    field_name,
                    DomainOperator::NotEqual,
                    id.into(),
                ));
            }
        }
        let found = environment
            .as_superuser(async |environment| {
                environment
                    .search(
                        Partner::NAME,
                        &domain,
                        &SearchOptions::new().limit(1).include_archived(),
                    )
                    .await
            })
            .await;
        Ok(found?
            .ids()
            .first()
            .map_or(Json::Bool(false), |id| Json::from(*id)))
    }
}
