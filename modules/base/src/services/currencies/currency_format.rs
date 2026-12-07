use crisol_core::Value;
use crisol_orm::{Environment, OrmError};
use rust_decimal::Decimal;

use crate::services::LanguageFormats;

/// How a currency writes amounts: its symbol before or after the amount
/// and its decimal places (Odoo's `format_amount`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurrencyFormat {
    pub symbol: String,
    pub symbol_before: bool,
    pub decimal_places: u32,
}

impl CurrencyFormat {
    pub const CURRENCY_MODEL: &'static str = "res.currency";
    pub const BEFORE: &'static str = "before";
    pub const NO_BREAK_SPACE: char = '\u{a0}';

    pub async fn load(environment: &mut Environment, currency_id: i64) -> Result<Self, OrmError> {
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Self::CURRENCY_MODEL, vec![currency_id])
                    .read(environment, &["symbol", "position", "decimal_places"])
                    .await
            })
            .await;
        let row = rows?.into_iter().next().unwrap_or_default();
        Ok(Self {
            symbol: row
                .get("symbol")
                .and_then(Value::as_text)
                .unwrap_or_default()
                .to_owned(),
            symbol_before: row.get("position").and_then(Value::as_text) == Some(Self::BEFORE),
            decimal_places: row
                .get("decimal_places")
                .and_then(Value::as_integer)
                .and_then(|places| u32::try_from(places).ok())
                .unwrap_or(2),
        })
    }

    pub fn format(&self, amount: Decimal, formats: &LanguageFormats) -> String {
        let number = formats.decimal(amount, self.decimal_places);
        match self.symbol_before {
            true => format!("{}{}{number}", self.symbol, Self::NO_BREAK_SPACE),
            false => format!("{number}{}{}", Self::NO_BREAK_SPACE, self.symbol),
        }
    }
}
