use crisol_core::Value;
use crisol_orm::{Environment, OrmError};
use crisol_qweb::{HtmlEscaper, QwebRecords, QwebValue, ValueArithmetic};
use rust_decimal::Decimal;

use crate::models::{Company, Currency};
use crate::services::{CurrencyFormat, LanguageFormats, QwebFieldFormatter};

pub struct QwebMonetary;

impl QwebMonetary {
    pub async fn format(
        environment: &mut Environment,
        formats: &LanguageFormats,
        amount: &QwebValue,
        currency: &QwebValue,
    ) -> Result<String, OrmError> {
        let amount = ValueArithmetic::to_decimal(amount).unwrap_or(Decimal::ZERO);
        let currency_id = match currency {
            QwebValue::Records(currency) if !currency.is_empty() => Some(currency.ids[0]),
            _ => Self::company_currency(environment).await?,
        };
        Ok(match currency_id {
            Some(currency_id) => HtmlEscaper::escape(
                &CurrencyFormat::load(environment, currency_id)
                    .await?
                    .format(amount, formats),
            ),
            None => formats.decimal(amount, QwebFieldFormatter::DEFAULT_DIGITS as u32),
        })
    }

    pub(crate) async fn record_currency(
        environment: &mut Environment,
        records: &QwebRecords,
    ) -> Result<QwebValue, OrmError> {
        let schema = environment.registry().model(&records.model)?.clone();
        for field in ["currency_id", "company_id"] {
            if schema.field(field).is_err() {
                continue;
            }
            let rows = environment
                .browse(&records.model, records.ids.to_vec())
                .read(environment, &[field])
                .await?;
            let Some(linked) = rows
                .first()
                .and_then(|row| row.get(field).and_then(Value::as_integer))
            else {
                continue;
            };
            let currency_id = match field {
                "currency_id" => Some(linked),
                _ => Self::currency_of_company(environment, linked).await?,
            };
            if let Some(currency_id) = currency_id {
                return Ok(QwebValue::Records(QwebRecords::new(
                    Currency::NAME,
                    vec![currency_id],
                )));
            }
        }
        Ok(QwebValue::Boolean(false))
    }

    async fn company_currency(environment: &mut Environment) -> Result<Option<i64>, OrmError> {
        match environment.context().company_id() {
            Some(company_id) => Self::currency_of_company(environment, company_id).await,
            None => Ok(None),
        }
    }

    async fn currency_of_company(
        environment: &mut Environment,
        company_id: i64,
    ) -> Result<Option<i64>, OrmError> {
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Company::NAME, vec![company_id])
                    .read(environment, &["currency_id"])
                    .await
            })
            .await;
        Ok(rows?
            .first()
            .and_then(|row| row.get("currency_id").and_then(Value::as_integer)))
    }
}
