use crisol_core::{Domain, FieldValues, Value};
use crisol_module_base::BaseModule;
use crisol_module_bus::BusModule;
use crisol_module_mail::MailModule;
use crisol_module_product::ProductModule;
use crisol_module_uom::UomModule;
use crisol_orm::{Environment, SearchOptions};
use crisol_testkit::TestDatabase;
use serde_json::json;

pub async fn database(label: &str) -> (TestDatabase, Environment) {
    let database = TestDatabase::with_modules(
        label,
        &[
            &BaseModule,
            &BusModule,
            &MailModule,
            &UomModule,
            &ProductModule,
        ],
    )
    .await;
    let environment = database.company_environment().await;
    (database, environment)
}

async fn variants(environment: &mut Environment, template: i64) -> Vec<FieldValues> {
    environment
        .search_read(
            "product.product",
            &Domain::equal("product_tmpl_id", json!(template)),
            &["combination_indices", "lst_price"],
            &SearchOptions::new(),
        )
        .await
        .unwrap()
}

async fn attribute(environment: &mut Environment, name: &str, values: &[&str]) -> (i64, Vec<i64>) {
    let attribute = environment
        .create(
            "product.attribute",
            vec![FieldValues::new().with("name", name)],
        )
        .await
        .unwrap()
        .ids()[0];
    let values = environment
        .create(
            "product.attribute.value",
            values
                .iter()
                .map(|value| {
                    FieldValues::new()
                        .with("name", *value)
                        .with("attribute_id", attribute)
                })
                .collect(),
        )
        .await
        .unwrap()
        .ids()
        .to_vec();
    (attribute, values)
}

#[tokio::test]
async fn attribute_lines_make_one_variant_per_combination() {
    let (_database, mut environment) = database("product_variants").await;
    let shirt = environment
        .create(
            "product.template",
            vec![
                FieldValues::new()
                    .with("name", "Polo")
                    .with("list_price", Value::Float(50.0)),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    assert_eq!(
        variants(&mut environment, shirt).await.len(),
        1,
        "a product starts with one variant"
    );

    let (color, colors) = attribute(&mut environment, "Color", &["Rojo", "Azul"]).await;
    let (size, sizes) = attribute(&mut environment, "Talla", &["S", "M"]).await;
    environment
        .create(
            "product.template.attribute.line",
            vec![
                FieldValues::new()
                    .with("product_tmpl_id", shirt)
                    .with("attribute_id", color)
                    .with("value_ids", Value::Ids(colors.clone())),
                FieldValues::new()
                    .with("product_tmpl_id", shirt)
                    .with("attribute_id", size)
                    .with("value_ids", Value::Ids(sizes.clone())),
            ],
        )
        .await
        .unwrap();
    assert_eq!(variants(&mut environment, shirt).await.len(), 4);

    let lines = environment
        .search_read(
            "product.template.attribute.line",
            &Domain::equal("attribute_id", json!(size)),
            &["id"],
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    let size_line = lines[0].get("id").and_then(Value::as_integer).unwrap();
    environment
        .browse("product.template.attribute.line", vec![size_line])
        .write(
            &mut environment,
            FieldValues::new().with("value_ids", Value::Ids(vec![sizes[0]])),
        )
        .await
        .unwrap();
    assert_eq!(
        variants(&mut environment, shirt).await.len(),
        2,
        "variants of a removed value are archived"
    );

    let blue = environment
        .search_read(
            "product.template.attribute.value",
            &Domain::equal("product_attribute_value_id", json!(colors[1])),
            &["id"],
            &SearchOptions::new(),
        )
        .await
        .unwrap()[0]
        .get("id")
        .and_then(Value::as_integer)
        .unwrap();
    environment
        .browse("product.template.attribute.value", vec![blue])
        .write(
            &mut environment,
            FieldValues::new().with("price_extra", Value::Float(7.5)),
        )
        .await
        .unwrap();
    let mut prices: Vec<f64> = variants(&mut environment, shirt)
        .await
        .iter()
        .filter_map(|row| match row.get("lst_price") {
            Some(Value::Float(price)) => Some(*price),
            _ => None,
        })
        .collect();
    prices.sort_by(f64::total_cmp);
    assert_eq!(prices, vec![50.0, 57.5]);

    let direct = environment
        .create(
            "product.product",
            vec![FieldValues::new().with("name", "Llavero")],
        )
        .await
        .unwrap()
        .ids()[0];
    let template = environment
        .browse("product.product", vec![direct])
        .read(&mut environment, &["product_tmpl_id"])
        .await
        .unwrap()[0]
        .get("product_tmpl_id")
        .and_then(Value::as_integer)
        .unwrap();
    assert_eq!(
        variants(&mut environment, template).await.len(),
        1,
        "a variant created directly is the only one"
    );
}

#[tokio::test]
async fn categories_show_their_full_path() {
    let (_database, mut environment) = database("product_categories").await;
    let goods = environment
        .create(
            "product.category",
            vec![FieldValues::new().with("name", "Bienes")],
        )
        .await
        .unwrap()
        .ids()[0];
    let textiles = environment
        .create(
            "product.category",
            vec![
                FieldValues::new()
                    .with("name", "Textiles")
                    .with("parent_id", goods),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let name = |rows: Vec<FieldValues>| rows[0].get("complete_name").cloned();
    let rows = environment
        .browse("product.category", vec![textiles])
        .read(&mut environment, &["complete_name"])
        .await
        .unwrap();
    assert_eq!(name(rows), Some(Value::from("Bienes / Textiles")));
    environment
        .browse("product.category", vec![goods])
        .write(
            &mut environment,
            FieldValues::new().with("name", "Mercadería"),
        )
        .await
        .unwrap();
    let rows = environment
        .browse("product.category", vec![textiles])
        .read(&mut environment, &["complete_name"])
        .await
        .unwrap();
    assert_eq!(
        name(rows),
        Some(Value::from("Mercadería / Textiles")),
        "renaming a parent renames its children"
    );
}
