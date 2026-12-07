use std::collections::HashMap;

use chrono::{NaiveDate, Utc};
use crisol_core::{Domain, DomainOperator, Value};
use crisol_orm::{ComputeArguments, Environment, OrmError, SearchOptions};
use rust_decimal::Decimal;
use serde_json::Value as Json;

use crate::models::{Company, CurrencyRate};

/// Rates against a company's currency (Odoo's `company_rate` and its
/// inverse, and a currency's current `rate`): a technical `rate` is
/// relative to the currency of rate 1, and a company rate divides it by the
/// latest rate of the company's currency, for that company or for every
/// company. A rate without a company is the current company's. Rates are
/// read as the superuser.
pub struct CompanyRates;

impl CompanyRates {
    pub const DECIMALS: u32 = 12;

    /// `company_rate` of each record of a compute.
    pub async fn compute(
        environment: &mut Environment,
        arguments: &Json,
    ) -> Result<Json, OrmError> {
        let records = ComputeArguments::records(arguments);
        let mut divisors = HashMap::new();
        let mut answer = Vec::with_capacity(records.len());
        for record in records {
            let company = Self::company(environment, record);
            let divisor = Self::cached_rate(environment, &mut divisors, company).await?;
            let rate = Self::decimal(&record["rate"]).unwrap_or(Decimal::ONE);
            answer.push(Self::json((rate / divisor).round_dp(Self::DECIMALS)));
        }
        Ok(Json::Array(answer))
    }

    /// The technical `rate` a written `company_rate` gives.
    pub async fn inverse(
        environment: &mut Environment,
        arguments: &Json,
    ) -> Result<Json, OrmError> {
        let values = ComputeArguments::values(arguments);
        let company = Self::company(environment, values);
        let company_rate = Self::decimal(&values["company_rate"]).unwrap_or(Decimal::ONE);
        let rate = company_rate * Self::last_rate(environment, company).await?;
        Ok(serde_json::json!({ "rate": Self::json(rate.round_dp(Self::DECIMALS)) }))
    }

    /// `rate` of each currency of a compute: its rate today against the
    /// current company's currency (Odoo's `_compute_current_rate`), every
    /// currency's rate read at once.
    pub async fn current(
        environment: &mut Environment,
        arguments: &Json,
    ) -> Result<Json, OrmError> {
        let company = environment.company_id();
        let divisor = Self::last_rate(environment, company).await?;
        let records = ComputeArguments::records(arguments);
        let currencies: Vec<i64> = records
            .iter()
            .filter_map(|record| record["id"].as_i64())
            .collect();
        let rates = Self::latest_rates(
            environment,
            &currencies,
            company,
            Some(Utc::now().date_naive()),
        )
        .await?;
        Ok(Json::Array(
            records
                .iter()
                .map(|record| {
                    let rate = record["id"]
                        .as_i64()
                        .and_then(|currency| rates.get(&currency).copied())
                        .unwrap_or(Decimal::ONE);
                    Self::json((rate / divisor).round_dp(Self::DECIMALS))
                })
                .collect(),
        ))
    }

    /// `is_current_company_currency` of each currency of a compute.
    pub async fn is_company_currency(
        environment: &mut Environment,
        arguments: &Json,
    ) -> Result<Json, OrmError> {
        let company_currency = match environment.company_id() {
            Some(company) => Self::currency_of(environment, company).await?,
            None => None,
        };
        Ok(Json::Array(
            ComputeArguments::records(arguments)
                .iter()
                .map(|record| {
                    let currency = record["id"].as_i64();
                    Json::Bool(currency.is_some() && currency == company_currency)
                })
                .collect(),
        ))
    }

    fn company(environment: &Environment, record: &Json) -> Option<i64> {
        record["company_id"]
            .as_i64()
            .or_else(|| environment.company_id())
    }

    async fn cached_rate(
        environment: &mut Environment,
        known: &mut HashMap<Option<i64>, Decimal>,
        company: Option<i64>,
    ) -> Result<Decimal, OrmError> {
        if let Some(rate) = known.get(&company) {
            return Ok(*rate);
        }
        let rate = Self::last_rate(environment, company).await?;
        known.insert(company, rate);
        Ok(rate)
    }

    /// The latest rate of the company's currency, 1 without one.
    async fn last_rate(
        environment: &mut Environment,
        company: Option<i64>,
    ) -> Result<Decimal, OrmError> {
        let Some(company) = company else {
            return Ok(Decimal::ONE);
        };
        let Some(currency) = Self::currency_of(environment, company).await? else {
            return Ok(Decimal::ONE);
        };
        Self::latest_rate(environment, currency, Some(company), None).await
    }

    async fn currency_of(
        environment: &mut Environment,
        company: i64,
    ) -> Result<Option<i64>, OrmError> {
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Company::NAME, vec![company])
                    .read(environment, &["currency_id"])
                    .await
            })
            .await;
        Ok(rows?
            .first()
            .and_then(|row| row.get("currency_id").and_then(Value::as_integer)))
    }

    /// The latest rate of a currency, for the company or every company, 1
    /// without one.
    async fn latest_rate(
        environment: &mut Environment,
        currency: i64,
        company: Option<i64>,
        until: Option<NaiveDate>,
    ) -> Result<Decimal, OrmError> {
        Ok(Self::latest_rates(environment, &[currency], company, until)
            .await?
            .get(&currency)
            .copied()
            .unwrap_or(Decimal::ONE))
    }

    /// The latest rate (up to a day) of each currency that has one, for the
    /// company or every company, in one read.
    async fn latest_rates(
        environment: &mut Environment,
        currencies: &[i64],
        company: Option<i64>,
        until: Option<NaiveDate>,
    ) -> Result<HashMap<i64, Decimal>, OrmError> {
        if currencies.is_empty() {
            return Ok(HashMap::new());
        }
        let mut domain = Domain::condition(
            "currency_id",
            DomainOperator::In,
            Json::from(currencies.to_vec()),
        )
        .and(Domain::condition("rate", DomainOperator::Greater, 0.into()))
        .and(Domain::condition(
            "company_id",
            DomainOperator::In,
            serde_json::json!([company.map_or(Json::Bool(false), Json::from), false]),
        ));
        if let Some(until) = until {
            domain = domain.and(Domain::condition(
                "name",
                DomainOperator::LessOrEqual,
                Json::from(until.to_string()),
            ));
        }
        let rates = environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        CurrencyRate::NAME,
                        &domain,
                        &["currency_id", "rate"],
                        &SearchOptions::new().order("name desc, id desc"),
                    )
                    .await
            })
            .await;
        let mut latest = HashMap::new();
        for rate in rates? {
            let currency = rate.get("currency_id").and_then(Value::as_integer);
            let value = rate.get("rate").and_then(Value::as_decimal);
            if let (Some(currency), Some(value)) = (currency, value) {
                latest.entry(currency).or_insert(value);
            }
        }
        Ok(latest)
    }

    fn decimal(value: &Json) -> Option<Decimal> {
        match value {
            Json::String(text) => text.parse().ok(),
            Json::Number(number) => number.to_string().parse().ok(),
            _ => None,
        }
        .filter(|rate: &Decimal| !rate.is_zero())
    }

    fn json(value: Decimal) -> Json {
        Json::from(value.normalize().to_string())
    }
}
