use crate::support::{SalesModule, TestDatabase};
use crisol_core::{DomainParser, FieldValues, Order};
use crisol_orm::{Environment, SearchOptions};
use serde_json::json;

async fn names(
    environment: &mut Environment,
    model: &str,
    domain: serde_json::Value,
) -> Vec<String> {
    let domain = DomainParser::parse(&domain).unwrap();
    let rows = environment
        .search_read(
            model,
            &domain,
            &["name"],
            &SearchOptions::new().order(Order::by("name")),
        )
        .await
        .unwrap();
    rows.iter()
        .map(|row| row.get("name").unwrap().as_text().unwrap().to_owned())
        .collect()
}

async fn seeded() -> (TestDatabase, Environment) {
    let database = TestDatabase::synchronized("domain", &[&SalesModule], &["sales"]).await;
    let mut environment = database.environment().await;
    let partners = environment
        .create(
            "test.partner",
            vec![
                FieldValues::new().with("name", "Acme").with("city", "Lima"),
                FieldValues::new()
                    .with("name", "Beta")
                    .with("city", "Cusco"),
                FieldValues::new().with("name", "Gamma"),
            ],
        )
        .await
        .unwrap();
    let ids = partners.ids().to_vec();
    environment
        .create(
            "sale.order",
            vec![
                FieldValues::new()
                    .with("name", "SO1")
                    .with("partner_id", ids[0]),
                FieldValues::new()
                    .with("name", "SO2")
                    .with("partner_id", ids[1])
                    .with("state", "sale"),
            ],
        )
        .await
        .unwrap();
    (database, environment)
}

#[tokio::test]
async fn odoo_null_semantics() {
    let (_database, mut environment) = seeded().await;
    assert_eq!(
        names(
            &mut environment,
            "test.partner",
            json!([["city", "!=", "Lima"]])
        )
        .await,
        ["Beta", "Gamma"]
    );
    assert_eq!(
        names(
            &mut environment,
            "test.partner",
            json!([["city", "=", false]])
        )
        .await,
        ["Gamma"]
    );
    assert_eq!(
        names(
            &mut environment,
            "test.partner",
            json!([["city", "in", ["Lima", false]]])
        )
        .await,
        ["Acme", "Gamma"]
    );
    assert_eq!(
        names(
            &mut environment,
            "test.partner",
            json!([["city", "not in", ["Lima"]]])
        )
        .await,
        ["Beta", "Gamma"]
    );
    assert!(
        names(
            &mut environment,
            "test.partner",
            json!([["city", "in", []]])
        )
        .await
        .is_empty()
    );
}

#[tokio::test]
async fn patterns_and_boolean_logic() {
    let (_database, mut environment) = seeded().await;
    assert_eq!(
        names(
            &mut environment,
            "test.partner",
            json!([["name", "ilike", "a"]])
        )
        .await,
        ["Acme", "Beta", "Gamma"]
    );
    assert_eq!(
        names(
            &mut environment,
            "test.partner",
            json!([["name", "=ilike", "a%"]])
        )
        .await,
        ["Acme"]
    );
    assert_eq!(
        names(
            &mut environment,
            "test.partner",
            json!([["name", "ilike", "100%"]])
        )
        .await,
        Vec::<String>::new()
    );
    assert_eq!(
        names(
            &mut environment,
            "test.partner",
            json!(["|", ["city", "=", "Lima"], "!", ["name", "like", "Gam"]])
        )
        .await,
        ["Acme", "Beta"]
    );
}

#[tokio::test]
async fn relational_paths_and_any() {
    let (_database, mut environment) = seeded().await;
    assert_eq!(
        names(
            &mut environment,
            "sale.order",
            json!([["partner_id.city", "=", "Cusco"]])
        )
        .await,
        ["SO2"]
    );
    assert_eq!(
        names(
            &mut environment,
            "test.partner",
            json!([["name", "!=", "x"], ["company_id", "=", false]])
        )
        .await
        .len(),
        3
    );
    assert_eq!(
        names(
            &mut environment,
            "sale.order",
            json!([["partner_id", "any", [["name", "=like", "A%"]]]])
        )
        .await,
        ["SO1"]
    );
}

#[tokio::test]
async fn company_rule_filters_other_companies() {
    let (database, mut environment) = seeded().await;
    let companies = environment
        .create(
            "test.company",
            vec![
                FieldValues::new().with("name", "One"),
                FieldValues::new().with("name", "Two"),
            ],
        )
        .await
        .unwrap();
    let (one, two) = (companies.ids()[0], companies.ids()[1]);
    environment
        .create(
            "test.partner",
            vec![
                FieldValues::new()
                    .with("name", "Only one")
                    .with("company_id", one),
            ],
        )
        .await
        .unwrap();
    environment
        .create(
            "test.partner",
            vec![
                FieldValues::new()
                    .with("name", "Only two")
                    .with("company_id", two),
            ],
        )
        .await
        .unwrap();
    environment.commit().await.unwrap();
    let mut scoped = database
        .environment()
        .await
        .with_context(|context| context.with_companies(vec![one]));
    let visible = names(
        &mut scoped,
        "test.partner",
        json!([["name", "=like", "Only%"]]),
    )
    .await;
    assert_eq!(visible, ["Only one"]);
}
