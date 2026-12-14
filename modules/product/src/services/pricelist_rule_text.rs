use crisol_core::{CodeTerm, UserMessage, Value};
use crisol_module_base::services::{CurrencyFormat, LanguageFormats};
use crisol_orm::{Environment, OrmError};
use rust_decimal::Decimal;
use serde_json::Value as Json;

use crate::ProductModule;
use crate::models::{Category, Pricelist, Product, Template};

/// What a pricelist rule applies to and the price it gives, as the rules list shows them.
pub struct PricelistRuleText;

impl PricelistRuleText {
    pub const ALL_PRODUCTS: CodeTerm = CodeTerm::new(ProductModule::NAME, "All Products", file!());
    pub const CATEGORY: CodeTerm = CodeTerm::new(ProductModule::NAME, "Category: %s", file!());
    pub const VARIANT: CodeTerm = CodeTerm::new(ProductModule::NAME, "Variant: %s", file!());
    pub const DISCOUNT: CodeTerm = CodeTerm::new(ProductModule::NAME, "%s% discount", file!());
    pub const FORMULA: CodeTerm = CodeTerm::new(
        ProductModule::NAME,
        "%s with %s% discount and %s extra fee",
        file!(),
    );
    pub const SALES_PRICE: CodeTerm = CodeTerm::new(ProductModule::NAME, "Sales Price", file!());
    pub const COST: CodeTerm = CodeTerm::new(ProductModule::NAME, "Cost", file!());
    pub const OTHER_PRICELIST: CodeTerm =
        CodeTerm::new(ProductModule::NAME, "Other Pricelist", file!());
    pub const MESSAGES: [CodeTerm; 8] = [
        Self::ALL_PRODUCTS,
        Self::CATEGORY,
        Self::VARIANT,
        Self::DISCOUNT,
        Self::FORMULA,
        Self::SALES_PRICE,
        Self::COST,
        Self::OTHER_PRICELIST,
    ];

    pub async fn applies_to(
        environment: &mut Environment,
        rule: &Json,
    ) -> Result<String, OrmError> {
        let target = |field: &str| rule.get(field).and_then(Json::as_i64);
        let (term, model, id) = match rule.get("applied_on").and_then(Json::as_str) {
            Some("2_product_category") => {
                (Some(Self::CATEGORY), Category::NAME, target("categ_id"))
            }
            Some("1_product") => (None, Template::NAME, target("product_tmpl_id")),
            Some("0_product_variant") => (Some(Self::VARIANT), Product::NAME, target("product_id")),
            _ => (None, Template::NAME, None),
        };
        let Some(id) = id else {
            return Ok(environment.translate(&Self::ALL_PRODUCTS));
        };
        let name = Self::name(environment, model, id).await?;
        Ok(match term {
            Some(term) => Self::fill(environment, term, &[name]),
            None => name,
        })
    }

    pub async fn price(environment: &mut Environment, rule: &Json) -> Result<String, OrmError> {
        let number = |field: &str| rule.get(field).and_then(Json::as_f64).unwrap_or_default();
        Ok(match rule.get("compute_price").and_then(Json::as_str) {
            Some("percentage") => Self::fill(
                environment,
                Self::DISCOUNT,
                &[Self::percent(number("percent_price"))],
            ),
            Some("formula") => {
                let base = match rule.get("base").and_then(Json::as_str) {
                    Some("standard_price") => Self::COST,
                    Some("pricelist") => Self::OTHER_PRICELIST,
                    _ => Self::SALES_PRICE,
                };
                let base = environment.translate(&base);
                let surcharge = Self::amount(environment, rule, number("price_surcharge")).await?;
                Self::fill(
                    environment,
                    Self::FORMULA,
                    &[base, Self::percent(number("price_discount")), surcharge],
                )
            }
            _ => Self::amount(environment, rule, number("fixed_price")).await?,
        })
    }

    fn fill(environment: &Environment, term: CodeTerm, arguments: &[String]) -> String {
        let translated = environment.translate(&term);
        arguments
            .iter()
            .fold(UserMessage::new(term), |message, argument| {
                message.argument(argument.clone())
            })
            .render(&translated)
    }

    fn percent(value: f64) -> String {
        if value.fract() == 0.0 {
            format!("{value:.0}")
        } else {
            format!("{value:.2}")
        }
    }

    async fn name(environment: &mut Environment, model: &str, id: i64) -> Result<String, OrmError> {
        Ok(environment
            .display_names(model, &[id])
            .await?
            .into_iter()
            .next()
            .map(|(_, name)| name)
            .unwrap_or_default())
    }

    async fn amount(
        environment: &mut Environment,
        rule: &Json,
        value: f64,
    ) -> Result<String, OrmError> {
        let amount = Decimal::from_f64_retain(value).unwrap_or_default();
        let Some(pricelist) = rule.get("pricelist_id").and_then(Json::as_i64) else {
            return Ok(format!("{value:.2}"));
        };
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Pricelist::NAME, vec![pricelist])
                    .read(environment, &["currency_id"])
                    .await
            })
            .await?;
        let Some(currency) = rows
            .first()
            .and_then(|row| row.get("currency_id"))
            .and_then(Value::as_integer)
        else {
            return Ok(format!("{value:.2}"));
        };
        let format = CurrencyFormat::load(environment, currency).await?;
        let language = environment.context().language().to_owned();
        let formats = LanguageFormats::load(environment, &language).await?;
        Ok(format.format(amount, &formats))
    }
}
