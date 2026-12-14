use crisol_core::{BoxFuture, ExternalIdentifier, FieldValues, Value};
use crisol_module_base::models::Company;
use crisol_orm::{DefaultsProvider, Environment, OrmError};

use crate::models::{Pricelist, Supplierinfo, Template};

/// Prices start in the company currency and products in units and the root category.
pub struct ProductDefaults;

impl ProductDefaults {
    pub const UNIT: ExternalIdentifier = ExternalIdentifier::from_static("uom.product_uom_unit");
    pub const MAIN_COMPANY: ExternalIdentifier =
        ExternalIdentifier::from_static("base.main_company");
    pub const ROOT_CATEGORY: ExternalIdentifier =
        ExternalIdentifier::from_static("product.product_category_all");

    async fn company_currency(environment: &mut Environment) -> Result<FieldValues, OrmError> {
        let company = match environment.context().company_id() {
            Some(company) => company,
            None => environment.reference(&Self::MAIN_COMPANY).await?,
        };
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Company::NAME, vec![company])
                    .read(environment, &["currency_id"])
                    .await
            })
            .await?;
        Ok(
            match rows
                .first()
                .and_then(|row| row.get("currency_id"))
                .and_then(Value::as_integer)
            {
                Some(currency) => FieldValues::new().with("currency_id", currency),
                None => FieldValues::new(),
            },
        )
    }

    async fn product(environment: &mut Environment) -> Result<FieldValues, OrmError> {
        let mut values = FieldValues::new();
        if let Ok(unit) = environment.reference(&Self::UNIT).await {
            values = values.with("uom_id", unit);
        }
        if let Ok(category) = environment.reference(&Self::ROOT_CATEGORY).await {
            values = values.with("categ_id", category);
        }
        Ok(values)
    }
}

impl DefaultsProvider for ProductDefaults {
    fn defaults<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
    ) -> BoxFuture<'a, Result<FieldValues, OrmError>> {
        Box::pin(async move {
            match model {
                Pricelist::NAME | Supplierinfo::NAME => Self::company_currency(environment).await,
                Template::NAME => Self::product(environment).await,
                _ => Ok(FieldValues::new()),
            }
        })
    }
}
