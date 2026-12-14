use chrono::{NaiveDate, NaiveTime, TimeZone, Utc};
use crisol_core::{CodeTerm, Domain, DomainOperator, Order, Value};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::json;

use super::VariantPrices;
use crate::ProductModule;
use crate::models::{Category, PricelistItem, Product};

pub struct PricelistEngine;

impl PricelistEngine {
    pub const LOOP: CodeTerm = CodeTerm::new(
        ProductModule::NAME,
        "A pricelist cannot be based on itself, even through other pricelists.",
        file!(),
    );
    const MAX_DEPTH: usize = 8;

    pub async fn price(
        environment: &mut Environment,
        pricelist: i64,
        product: i64,
        quantity: f64,
        date: NaiveDate,
    ) -> Result<f64, OrmError> {
        environment
            .as_superuser(async |environment| {
                Self::price_at_depth(environment, pricelist, product, quantity, date, 0).await
            })
            .await
    }

    async fn price_at_depth(
        environment: &mut Environment,
        pricelist: i64,
        product: i64,
        quantity: f64,
        date: NaiveDate,
        depth: usize,
    ) -> Result<f64, OrmError> {
        if depth > Self::MAX_DEPTH {
            return Err(environment.user_error(Self::LOOP));
        }
        let facts = ProductFacts::read(environment, product).await?;
        let Some(rule) = Self::rule(environment, pricelist, &facts, quantity, date).await? else {
            return Ok(facts.list_price);
        };
        let number = |name: &str| match rule.get(name) {
            Some(Value::Float(number)) => *number,
            Some(Value::Integer(number)) => *number as f64,
            _ => 0.0,
        };
        let base = match rule.get("base").and_then(Value::as_text) {
            Some("standard_price") => facts.standard_price,
            Some("pricelist") => match rule.get("base_pricelist_id").and_then(Value::as_integer) {
                Some(other) => {
                    Box::pin(Self::price_at_depth(
                        environment,
                        other,
                        product,
                        quantity,
                        date,
                        depth + 1,
                    ))
                    .await?
                }
                None => facts.list_price,
            },
            _ => facts.list_price,
        };
        Ok(match rule.get("compute_price").and_then(Value::as_text) {
            Some("fixed") => number("fixed_price"),
            Some("percentage") => base * (1.0 - number("percent_price") / 100.0),
            _ => {
                let mut price = base * (1.0 - number("price_discount") / 100.0);
                let rounding = number("price_round");
                if rounding > 0.0 {
                    price = (price / rounding).round() * rounding;
                }
                price += number("price_surcharge");
                let (minimum, maximum) = (number("price_min_margin"), number("price_max_margin"));
                if minimum != 0.0 {
                    price = price.max(base + minimum);
                }
                if maximum != 0.0 {
                    price = price.min(base + maximum);
                }
                price
            }
        })
    }

    async fn rule(
        environment: &mut Environment,
        pricelist: i64,
        facts: &ProductFacts,
        quantity: f64,
        date: NaiveDate,
    ) -> Result<Option<crisol_core::FieldValues>, OrmError> {
        let moment = Utc
            .from_utc_datetime(&date.and_time(NaiveTime::MIN))
            .to_rfc3339();
        let scope = Domain::equal("applied_on", json!("3_global"))
            .or(Domain::equal("applied_on", json!("2_product_category"))
                .and(Domain::is_in("categ_id", json!(facts.categories))))
            .or(Domain::equal("applied_on", json!("1_product"))
                .and(Domain::equal("product_tmpl_id", json!(facts.template))))
            .or(Domain::equal("applied_on", json!("0_product_variant"))
                .and(Domain::equal("product_id", json!(facts.product))));
        let domain = Domain::equal("pricelist_id", json!(pricelist))
            .and(scope)
            .and(Domain::condition(
                "min_quantity",
                DomainOperator::LessOrEqual,
                json!(quantity),
            ))
            .and(
                Domain::equal("date_start", json!(false)).or(Domain::condition(
                    "date_start",
                    DomainOperator::LessOrEqual,
                    json!(moment),
                )),
            )
            .and(
                Domain::equal("date_end", json!(false)).or(Domain::condition(
                    "date_end",
                    DomainOperator::GreaterOrEqual,
                    json!(moment),
                )),
            );
        let fields = [
            "categ_id",
            "compute_price",
            "fixed_price",
            "percent_price",
            "base",
            "base_pricelist_id",
            "price_discount",
            "price_surcharge",
            "price_round",
            "price_min_margin",
            "price_max_margin",
        ];
        let mut rules = environment
            .search_read(
                PricelistItem::NAME,
                &domain,
                &fields,
                &SearchOptions::new().order(
                    Order::by("applied_on")
                        .then_by_descending("min_quantity")
                        .then_by_descending("id"),
                ),
            )
            .await?;
        rules.sort_by_key(|rule| {
            let depth = rule
                .get("categ_id")
                .and_then(Value::as_integer)
                .and_then(|category| {
                    facts
                        .categories
                        .iter()
                        .position(|ancestor| *ancestor == category)
                })
                .map_or(0, |position| facts.categories.len() - position);
            std::cmp::Reverse(depth)
        });
        Ok(rules.into_iter().next())
    }
}

struct ProductFacts {
    product: i64,
    template: i64,
    categories: Vec<i64>,
    list_price: f64,
    standard_price: f64,
}

impl ProductFacts {
    async fn read(environment: &mut Environment, product: i64) -> Result<Self, OrmError> {
        let rows = environment
            .browse(Product::NAME, vec![product])
            .read(
                environment,
                &[
                    "product_tmpl_id",
                    "categ_id",
                    "list_price",
                    "standard_price",
                    "product_template_attribute_value_ids",
                ],
            )
            .await?;
        let row = rows.first().cloned().unwrap_or_default();
        let number = |name: &str| match row.get(name) {
            Some(Value::Float(number)) => *number,
            _ => 0.0,
        };
        let combination = match row.get("product_template_attribute_value_ids") {
            Some(Value::Ids(ids)) => ids.clone(),
            _ => Vec::new(),
        };
        let extra = VariantPrices::extras(
            environment,
            &[json!({ "product_template_attribute_value_ids": combination })],
        )
        .await?
        .first()
        .copied()
        .unwrap_or_default();
        let mut categories = Vec::new();
        if let Some(category) = row.get("categ_id").and_then(Value::as_integer) {
            let path = environment
                .browse(Category::NAME, vec![category])
                .read(environment, &["parent_path"])
                .await?;
            categories = path
                .first()
                .and_then(|row| row.get("parent_path"))
                .and_then(Value::as_text)
                .map(|path| path.split('/').filter_map(|id| id.parse().ok()).collect())
                .unwrap_or_else(|| vec![category]);
        }
        Ok(Self {
            product,
            template: row
                .get("product_tmpl_id")
                .and_then(Value::as_integer)
                .unwrap_or_default(),
            categories,
            list_price: number("list_price") + extra,
            standard_price: number("standard_price"),
        })
    }
}
