use std::collections::HashMap;

use crisol_core::{Domain, Value};
use crisol_orm::{Environment, OrmError, SearchOptions};
use rust_decimal::Decimal;
use serde_json::json;

use crate::models::AnalyticLine;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct AccountTotals {
    pub debit: Decimal,
    pub credit: Decimal,
}

impl AccountTotals {
    pub fn balance(self) -> Decimal {
        self.credit - self.debit
    }

    fn add(&mut self, amount: Decimal) {
        if amount.is_sign_negative() {
            self.debit -= amount;
        } else {
            self.credit += amount;
        }
    }
}

pub struct AccountBalances;

impl AccountBalances {
    pub async fn of(
        environment: &mut Environment,
        accounts: &[i64],
    ) -> Result<HashMap<i64, AccountTotals>, OrmError> {
        let mut totals: HashMap<i64, AccountTotals> = HashMap::new();
        if accounts.is_empty() {
            return Ok(totals);
        }
        let lines = environment
            .search_read(
                AnalyticLine::NAME,
                &Domain::is_in("account_id", json!(accounts)),
                &["account_id", "amount"],
                &SearchOptions::new(),
            )
            .await?;
        for line in lines {
            let Some(account) = line.get("account_id").and_then(Value::as_integer) else {
                continue;
            };
            if let Some(Value::Decimal(amount)) = line.get("amount") {
                totals.entry(account).or_default().add(*amount);
            }
        }
        Ok(totals)
    }
}
