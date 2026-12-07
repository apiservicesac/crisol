use crisol_core::{Domain, DomainOperator, Value};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::{Map, Value as Json, json};

use crate::models::{Company, Country, CountryState, Group, Language, ReflectedField, User};
use crate::services::{GroupImplication, NewUserGroups, XmlReferences};

/// The values of General Settings (Odoo's `base_setup`): active internal
/// users, active languages and companies, and the current company's card.
pub struct GeneralSettings;

impl GeneralSettings {
    pub async fn values(environment: &mut Environment) -> Result<Map<String, Json>, OrmError> {
        environment.enter_sudo();
        let values = Self::read(environment).await;
        environment.leave_sudo();
        values
    }

    async fn read(environment: &mut Environment) -> Result<Map<String, Json>, OrmError> {
        let mut values = Map::new();
        values.insert(
            "active_user_count".to_owned(),
            json!(Self::internal_users(environment).await?),
        );
        values.insert(
            "language_count".to_owned(),
            json!(
                environment
                    .search_count(Language::NAME, &Domain::all())
                    .await?
            ),
        );
        values.insert(
            "company_count".to_owned(),
            json!(
                environment
                    .search_count(Company::NAME, &Domain::all())
                    .await?
            ),
        );
        values.insert(
            "company_informations".to_owned(),
            json!(Self::company_informations(environment).await?),
        );
        Ok(values)
    }

    /// Active users who are internal: members of a group that implies Internal User.
    async fn internal_users(environment: &mut Environment) -> Result<i64, OrmError> {
        let internal = XmlReferences::record_id(environment, NewUserGroups::INTERNAL_USER).await?;
        let groups = environment
            .search(Group::NAME, &Domain::all(), &SearchOptions::new())
            .await?;
        let mut internal_groups = Vec::new();
        for group_id in groups.ids() {
            if GroupImplication::all_implied(environment, &[*group_id])
                .await?
                .contains(&internal)
            {
                internal_groups.push(*group_id);
            }
        }
        environment
            .search_count(
                User::NAME,
                &Domain::condition("group_ids", DomainOperator::In, json!(internal_groups)),
            )
            .await
    }

    /// The address and tax id of the current company, as Odoo's
    /// `company_informations`: street, street 2, zip and city, state,
    /// country, then the tax id with the country's label.
    async fn company_informations(environment: &mut Environment) -> Result<String, OrmError> {
        let Some(company_id) = environment.company_id() else {
            return Ok(String::new());
        };
        let rows = environment
            .browse(Company::NAME, vec![company_id])
            .read(
                environment,
                &[
                    "street",
                    "street2",
                    "zip",
                    "city",
                    "state_id",
                    "country_id",
                    "vat",
                ],
            )
            .await?;
        let Some(company) = rows.first() else {
            return Ok(String::new());
        };
        let text = |name: &str| {
            company
                .get(name)
                .and_then(Value::as_text)
                .filter(|value| !value.is_empty())
                .map(str::to_owned)
        };
        let mut lines: Vec<String> = [text("street"), text("street2")]
            .into_iter()
            .flatten()
            .collect();
        match (text("zip"), text("city")) {
            (Some(zip), Some(city)) => lines.push(format!("{zip} - {city}")),
            (Some(single), None) | (None, Some(single)) => lines.push(single),
            (None, None) => {}
        }
        for (field, model) in [
            ("state_id", CountryState::NAME),
            ("country_id", Country::NAME),
        ] {
            if let Some(id) = company.get(field).and_then(Value::as_integer) {
                lines.extend(environment.display_names(model, &[id]).await?.remove(&id));
            }
        }
        let mut vat_label = None;
        if let Some(country_id) = company.get("country_id").and_then(Value::as_integer) {
            let country = environment
                .browse(Country::NAME, vec![country_id])
                .read(environment, &["vat_label"])
                .await?;
            vat_label = country
                .first()
                .and_then(|row| row.get("vat_label").and_then(Value::as_text))
                .filter(|label| !label.is_empty())
                .map(str::to_owned);
        }
        if let Some(vat) = text("vat") {
            let label = match vat_label {
                Some(label) => label,
                None => Self::vat_field_label(environment).await?,
            };
            lines.push(format!("{label}: {vat}"));
        }
        Ok(lines.join("\n"))
    }

    /// The label of the company's tax id field, in the user's language.
    async fn vat_field_label(environment: &mut Environment) -> Result<String, OrmError> {
        let domain = Domain::condition("model", DomainOperator::Equal, json!(Company::NAME)).and(
            Domain::condition("name", DomainOperator::Equal, json!("vat")),
        );
        let rows = environment
            .search_read(
                ReflectedField::NAME,
                &domain,
                &["field_description"],
                &SearchOptions::new().limit(1),
            )
            .await?;
        Ok(rows
            .first()
            .and_then(|row| row.get("field_description").and_then(Value::as_text))
            .map(str::to_owned)
            .unwrap_or_default())
    }
}
