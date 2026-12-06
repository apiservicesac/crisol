use std::collections::HashMap;

use crisol_core::{Domain, DomainOperator, Value};
use crisol_orm::{ComputeArguments, Environment, OrmError, SearchOptions};
use rust_decimal::Decimal;
use serde_json::Value as Json;

use crate::models::{Company, CurrencyRate};

/// Rates against a company's currency (Odoo's `company_rate` and its
/// inverse): a technical `rate` is relative to the currency of rate 1, and
/// a company rate divides it by the latest rate of the company's currency,
/// for that company or for every company. A rate without a company is the
/// current company's.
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
        environment.enter_sudo();
        let rate = Self::read_last_rate(environment, company).await;
        environment.leave_sudo();
        rate
    }

    async fn read_last_rate(
        environment: &mut Environment,
        company: i64,
    ) -> Result<Decimal, OrmError> {
        let currency = environment
            .browse(Company::NAME, vec![company])
            .read(environment, &["currency_id"])
            .await?
            .first()
            .and_then(|row| row.get("currency_id").and_then(Value::as_integer));
        let Some(currency) = currency else {
            return Ok(Decimal::ONE);
        };
        let domain = Domain::condition("currency_id", DomainOperator::Equal, currency.into())
            .and(Domain::condition("rate", DomainOperator::Greater, 0.into()))
            .and(Domain::condition(
                "company_id",
                DomainOperator::In,
                serde_json::json!([company, false]),
            ));
        let rates = environment
            .search_read(
                CurrencyRate::NAME,
                &domain,
                &["rate"],
                &SearchOptions::new().order("name desc").limit(1),
            )
            .await?;
        Ok(rates
            .first()
            .and_then(|row| row.get("rate").and_then(Value::as_decimal))
            .filter(|rate| !rate.is_zero())
            .unwrap_or(Decimal::ONE))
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
