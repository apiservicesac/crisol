use chrono::NaiveDate;
use crisol_core::typed::Many2one;
use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};
use rust_decimal::Decimal;

use crate::models::{Company, Currency, InverseRate};
use crate::services::CompanyRates;

/// `res.currency.rate`: the rate of a currency on a date, for one company or
/// for all of them, against the currency whose rate is 1.
#[model(
    name = "res.currency.rate",
    description = "Currency Rate",
    order = "name desc, id",
    unique = "name, currency_id, company_id"
)]
pub struct CurrencyRate {
    pub id: i64,
    #[field(string = "Date", help = "Day the rate applies from", required, index)]
    pub name: NaiveDate,
    #[field(
        string = "Technical Rate",
        digits = (16, 12),
        help = "The rate of the currency to the currency of rate 1",
        required,
        default = 1
    )]
    pub rate: Decimal,
    #[field(
        string = "Company Rate",
        digits = (16, 12),
        help = "The currency of rate 1 to the rate of the currency.",
        compute = "compute_company_rate",
        inverse = "inverse_company_rate",
        depends = ["rate", "name", "currency_id", "company_id"]
    )]
    pub company_rate: Decimal,
    #[field(
        string = "Inverse Company Rate",
        digits = (16, 12),
        help = "The rate of the currency to the currency of rate 1 ",
        compute = InverseRate,
        inverse = InverseRate,
        depends = ["company_rate"]
    )]
    pub inverse_company_rate: Decimal,
    #[field(
        string = "Currency",
        help = "Currency the rate is for",
        required,
        on_delete = "cascade"
    )]
    pub currency_id: Many2one<Currency>,
    #[field(
        string = "Company",
        help = "Company using the rate; empty means every company"
    )]
    pub company_id: Many2one<Company>,
}

#[methods]
impl CurrencyRate {
    /// The rate against the company's currency (Odoo's `_compute_company_rate`)
    #[api(private)]
    async fn compute_company_rate(
        environment: &mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        let _ = records;
        CompanyRates::compute(environment, &arguments).await
    }

    /// The technical rate of a written company rate (Odoo's `_inverse_company_rate`)
    #[api(private)]
    async fn inverse_company_rate(
        environment: &mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        let _ = records;
        CompanyRates::inverse(environment, &arguments).await
    }
}
