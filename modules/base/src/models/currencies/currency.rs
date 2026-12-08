use std::collections::HashMap;

use chrono::NaiveDate;
use crisol_core::typed::One2many;
use crisol_core::{Domain, Value};
use crisol_macros::{methods, model};
use crisol_orm::{ComputeArguments, Environment, OrmError, RecordSet, SearchOptions};
use rust_decimal::Decimal;

use crate::models::{CurrencyInverseRate, CurrencyRate};
use crate::services::CompanyRates;

/// `res.currency`: ISO 4217 currencies, how amounts in them are rounded and
/// written, and their exchange rates.
#[model(
    name = "res.currency",
    description = "Currency",
    order = "active desc, name",
    unique = "name"
)]
pub struct Currency {
    pub id: i64,
    #[field(string = "Code", help = "ISO 4217 code, e.g. USD", required)]
    pub name: String,
    #[field(
        string = "Name",
        help = "Full name of the currency, e.g. US Dollar",
        translate
    )]
    pub full_name: Option<String>,
    #[field(help = "Symbol shown next to amounts", required)]
    pub symbol: String,
    #[field(
        string = "Symbol Position",
        help = "Whether the symbol goes before or after the amount",
        selection = [("after", "After Amount"), ("before", "Before Amount")],
        default = "after"
    )]
    pub position: String,
    #[field(string = "Rounding", help = "Smallest unit, e.g. 0.01", digits = (12, 6))]
    pub rounding: Decimal,
    #[field(
        string = "Decimal places",
        help = "Digits shown after the decimal point",
        default = 2
    )]
    pub decimal_places: i64,
    #[field(
        string = "Currency numeric code",
        help = "ISO 4217 numeric code, e.g. 840"
    )]
    pub iso_numeric: Option<i64>,
    #[field(
        string = "Currency Unit",
        help = "Name of the unit, used to write amounts in words",
        translate
    )]
    pub currency_unit_label: Option<String>,
    #[field(
        string = "Currency Subunit",
        help = "Name of the hundredth part, used to write amounts in words",
        translate
    )]
    pub currency_subunit_label: Option<String>,
    #[field(help = "Inactive currencies are hidden", default = true)]
    pub active: bool,
    #[field(
        string = "Rates",
        help = "Exchange rates by date and company",
        inverse = "currency_id"
    )]
    pub rate_ids: One2many<CurrencyRate>,
    #[field(
        string = "Current Rate",
        digits = (16, 12),
        help = "The rate of the currency to the currency of rate 1.",
        compute = "compute_current_rate",
        depends = ["rate_ids"]
    )]
    pub rate: Decimal,
    #[field(
        string = "Inverse Rate",
        digits = (16, 12),
        help = "The currency of rate 1 to the rate of the currency.",
        compute = CurrencyInverseRate,
        depends = ["rate"]
    )]
    pub inverse_rate: Decimal,
    #[field(string = "Date", compute = "compute_date", depends = ["rate_ids"])]
    pub date: Option<NaiveDate>,
    #[field(compute = "compute_is_current_company_currency", depends = ["id"])]
    pub is_current_company_currency: bool,
}

#[methods]
impl Currency {
    /// The rate today against the current company's currency (Odoo's `_compute_current_rate`)
    #[api(private)]
    async fn compute_current_rate(
        environment: &mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        let _ = records;
        CompanyRates::current(environment, &arguments).await
    }

    /// The day of the currency's latest rate (Odoo's `_compute_date`)
    #[api(private)]
    async fn compute_date(
        environment: &mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        let _ = records;
        let records = ComputeArguments::records(&arguments);
        let currencies: Vec<i64> = records
            .iter()
            .filter_map(|record| record["id"].as_i64())
            .collect();
        let rates = environment
            .search_read(
                CurrencyRate::NAME,
                &Domain::is_in("currency_id", currencies.into()),
                &["currency_id", "name"],
                &SearchOptions::new().order("name desc, id desc"),
            )
            .await?;
        let mut latest: HashMap<i64, serde_json::Value> = HashMap::new();
        for rate in &rates {
            if let (Some(currency), Some(day)) = (
                rate.get("currency_id").and_then(Value::as_integer),
                rate.get("name"),
            ) {
                latest.entry(currency).or_insert_with(|| day.to_json());
            }
        }
        Ok(serde_json::Value::Array(
            records
                .iter()
                .map(|record| {
                    record["id"]
                        .as_i64()
                        .and_then(|currency| latest.get(&currency).cloned())
                        .unwrap_or(serde_json::Value::Bool(false))
                })
                .collect(),
        ))
    }

    /// Whether the currency is the current company's (Odoo's `_compute_is_current_company_currency`)
    #[api(private)]
    async fn compute_is_current_company_currency(
        environment: &mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        let _ = records;
        CompanyRates::is_company_currency(environment, &arguments).await
    }
}
