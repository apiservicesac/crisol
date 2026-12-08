use crisol_core::Value;
use crisol_orm::{Environment, OrmError};

use crate::models::{Company, Country};

/// A field of the current company's country, read as the superuser: views
/// follow it as Odoo's do (`self.env.company.country_id`).
pub struct CompanyCountry;

impl CompanyCountry {
    /// The value of `field_name` on the country of the current company;
    /// `None` without a company or a country.
    pub async fn read(
        environment: &mut Environment,
        field_name: &str,
    ) -> Result<Option<Value>, OrmError> {
        let Some(company_id) = environment.context().company_id() else {
            return Ok(None);
        };

        environment
            .as_superuser(async |environment| {
                Self::read_unchecked(environment, company_id, field_name).await
            })
            .await
    }

    async fn read_unchecked(
        environment: &mut Environment,
        company_id: i64,
        field_name: &str,
    ) -> Result<Option<Value>, OrmError> {
        let companies = environment
            .browse(Company::NAME, vec![company_id])
            .read(environment, &["country_id"])
            .await?;
        let Some(country_id) = companies
            .first()
            .and_then(|company| company.get("country_id"))
            .and_then(Value::as_integer)
        else {
            return Ok(None);
        };
        let countries = environment
            .browse(Country::NAME, vec![country_id])
            .read(environment, &[field_name])
            .await?;
        Ok(countries
            .first()
            .and_then(|country| country.get(field_name))
            .filter(|value| !value.is_null())
            .cloned())
    }
}
