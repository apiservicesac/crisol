use crisol_core::{Domain, DomainOperator};
use crisol_orm::{ComputeArguments, Environment, OrmError, SearchOptions};
use serde_json::Value as Json;

use crate::models::Partner;

/// Another contact sharing a contact's tax ID or company registry number,
/// archived ones included, so that it can be reactivated instead of
/// duplicated (Odoo's `_compute_same_vat_partner_id`). Only contacts without
/// a parent company are checked, and the contact's own people and
/// addresses (its children, or those it is the commercial entity of) and
/// contacts of other companies or countries never count.
pub struct PartnerDuplicates;

impl PartnerDuplicates {
    /// `same_vat_partner_id` of each record of a compute; a one-character
    /// tax ID (Odoo's "no tax ID" mark, `/`) is not checked.
    pub async fn same_vat(
        environment: &mut Environment,
        arguments: &Json,
    ) -> Result<Json, OrmError> {
        let mut answer = Vec::new();
        for record in ComputeArguments::records(arguments) {
            let vat = record["vat"].as_str().filter(|vat| vat.chars().count() > 1);
            let found = match vat {
                Some(vat) if !Self::has_parent(record) => {
                    let mut domain = Domain::condition("vat", DomainOperator::Equal, vat.into());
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

    /// `same_company_registry_partner_id` of each record of a compute.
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
                    let domain = Domain::condition(
                        "company_registry",
                        DomainOperator::Equal,
                        registry.into(),
                    );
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

    /// `field` is the record's value or empty.
    fn own_or_none(field_name: &str, id: i64) -> Domain {
        Domain::condition(
            field_name,
            DomainOperator::In,
            serde_json::json!([id, false]),
        )
    }

    /// The first other contact matching `domain` within the record's
    /// company, as the superuser.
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
