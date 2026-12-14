use chrono::NaiveDate;
use crisol_core::{ExternalIdentifier, FieldValues, Value};
use crisol_module_product::services::PricelistEngine;

use crate::variant_test::database;

#[tokio::test]
async fn pricelists_pick_the_most_specific_rule_for_the_quantity_and_date() {
    let (_database, mut environment) = database("product_pricelists").await;
    let usd = environment
        .reference(&ExternalIdentifier::from_static("base.USD"))
        .await
        .unwrap();
    let textiles = environment
        .create(
            "product.category",
            vec![FieldValues::new().with("name", "Textiles")],
        )
        .await
        .unwrap()
        .ids()[0];
    let polo = environment
        .create(
            "product.product",
            vec![
                FieldValues::new()
                    .with("name", "Polo")
                    .with("list_price", Value::Float(100.0))
                    .with("standard_price", Value::Float(60.0))
                    .with("categ_id", textiles),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let retail = environment
        .create(
            "product.pricelist",
            vec![
                FieldValues::new()
                    .with("name", "Minoristas")
                    .with("currency_id", usd),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let rule = |values: FieldValues| values.with("pricelist_id", retail);
    environment
        .create(
            "product.pricelist.item",
            vec![
                rule(
                    FieldValues::new()
                        .with("applied_on", "3_global")
                        .with("compute_price", "percentage")
                        .with("percent_price", Value::Float(10.0)),
                ),
                rule(
                    FieldValues::new()
                        .with("applied_on", "2_product_category")
                        .with("categ_id", textiles)
                        .with("compute_price", "fixed")
                        .with("fixed_price", Value::Float(85.0))
                        .with("min_quantity", Value::Float(10.0)),
                ),
            ],
        )
        .await
        .unwrap();
    let day = NaiveDate::from_ymd_opt(2027, 3, 1).unwrap();
    assert_eq!(
        PricelistEngine::price(&mut environment, retail, polo, 1.0, day)
            .await
            .unwrap(),
        90.0
    );
    assert_eq!(
        PricelistEngine::price(&mut environment, retail, polo, 12.0, day)
            .await
            .unwrap(),
        85.0,
        "the category rule wins from ten units"
    );

    let wholesale = environment
        .create(
            "product.pricelist",
            vec![
                FieldValues::new()
                    .with("name", "Mayoristas")
                    .with("currency_id", usd),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    environment
        .create(
            "product.pricelist.item",
            vec![
                FieldValues::new()
                    .with("pricelist_id", wholesale)
                    .with("applied_on", "3_global")
                    .with("compute_price", "formula")
                    .with("base", "pricelist")
                    .with("base_pricelist_id", retail)
                    .with("price_discount", Value::Float(5.0))
                    .with("price_round", Value::Float(1.0))
                    .with("price_surcharge", Value::Float(-0.01)),
            ],
        )
        .await
        .unwrap();
    assert_eq!(
        PricelistEngine::price(&mut environment, wholesale, polo, 1.0, day)
            .await
            .unwrap(),
        85.99
    );

    let cost_plus = environment
        .create(
            "product.pricelist",
            vec![
                FieldValues::new()
                    .with("name", "Costo más")
                    .with("currency_id", usd),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    environment
        .create(
            "product.pricelist.item",
            vec![
                FieldValues::new()
                    .with("pricelist_id", cost_plus)
                    .with("applied_on", "3_global")
                    .with("compute_price", "formula")
                    .with("base", "standard_price")
                    .with("price_discount", Value::Float(-50.0))
                    .with("price_max_margin", Value::Float(20.0))
                    .with("date_end", Value::from("2027-02-01 00:00:00")),
            ],
        )
        .await
        .unwrap();
    assert_eq!(
        PricelistEngine::price(
            &mut environment,
            cost_plus,
            polo,
            1.0,
            NaiveDate::from_ymd_opt(2027, 1, 15).unwrap()
        )
        .await
        .unwrap(),
        80.0
    );
    assert_eq!(
        PricelistEngine::price(&mut environment, cost_plus, polo, 1.0, day)
            .await
            .unwrap(),
        100.0,
        "an expired rule leaves the sales price"
    );
}
