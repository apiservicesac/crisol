use crate::support::{SalesModule, SalesStockModule, TestDatabase};
use crisol_core::{FieldValues, Value};

#[tokio::test]
async fn bridge_module_is_auto_installed_and_extends_the_model() {
    let database = TestDatabase::synchronized(
        "inherit_fields",
        &[&SalesModule, &SalesStockModule],
        &["sales"],
    )
    .await;
    let schema = database.registry.model("sale.order").unwrap();
    assert!(schema.has_field("delivery_status"));
    assert_eq!(schema.modules(), vec!["sales", "sales_stock"]);
    assert_eq!(database.registry.module_order(), ["sales", "sales_stock"]);
}

#[tokio::test]
async fn override_runs_around_the_original_like_super() {
    let database = TestDatabase::synchronized(
        "inherit_methods",
        &[&SalesModule, &SalesStockModule],
        &["sales"],
    )
    .await;
    let chain = database
        .registry
        .method("sale.order", "action_confirm")
        .unwrap();
    assert_eq!(chain.call_order(), ["sales_stock", "sales"]);

    let mut environment = database.environment().await;
    let partner = environment
        .create(
            "test.partner",
            vec![FieldValues::new().with("name", "Acme")],
        )
        .await
        .unwrap();
    let orders = environment
        .create(
            "sale.order",
            vec![
                FieldValues::new()
                    .with("name", "SO1")
                    .with("partner_id", partner.ids()[0]),
            ],
        )
        .await
        .unwrap();
    let trace = orders
        .call(&mut environment, "action_confirm", serde_json::json!({}))
        .await
        .unwrap();
    assert_eq!(trace, serde_json::json!(["sales", "sales_stock"]));
    let row = &orders
        .read(&mut environment, &["state", "delivery_status"])
        .await
        .unwrap()[0];
    assert_eq!(row.get("state"), Some(&Value::from("sale")));
    assert_eq!(row.get("delivery_status"), Some(&Value::from("pending")));
}

#[tokio::test]
async fn without_the_bridge_the_original_runs_alone() {
    let database = TestDatabase::synchronized("inherit_alone", &[&SalesModule], &["sales"]).await;
    assert_eq!(
        database
            .registry
            .method("sale.order", "action_confirm")
            .unwrap()
            .call_order(),
        ["sales"]
    );
    assert!(
        !database
            .registry
            .model("sale.order")
            .unwrap()
            .has_field("delivery_status")
    );
}
