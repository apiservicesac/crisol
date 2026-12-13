use crate::support::{
    Partner, SaleOrder, SaleOrderDelivery, SaleOrderLine, SalesModule, SalesStockModule,
    TestDatabase,
};
use crisol_core::typed::TypedModel;
use crisol_core::{FieldValues, Value};
use crisol_orm::{NamedPermission, Operation, OrmError};
use rust_decimal::Decimal;

fn line(name: &str, quantity: i64, price: i64) -> FieldValues {
    FieldValues::new()
        .with("name", name)
        .with("quantity", quantity)
        .with("price_unit", price)
}

#[tokio::test]
async fn macro_declared_modules_compute_override_and_read_typed_records() {
    let database = TestDatabase::synchronized(
        "macros_sales",
        &[&SalesModule, &SalesStockModule],
        &["sales"],
    )
    .await;
    let chain = database
        .registry
        .method(SaleOrder::NAME, "action_confirm")
        .unwrap();
    assert_eq!(chain.call_order(), ["sales_stock", "sales"]);
    assert_eq!(chain.description, "Confirm the quotation");
    assert_eq!(
        chain.permission,
        NamedPermission::parse("sale.order.confirm")
    );
    assert_eq!(chain.operation(), Operation::parse("confirm"));
    let count_chain = database
        .registry
        .method(SaleOrder::NAME, "order_count")
        .unwrap();
    assert_eq!(count_chain.description, "Count the orders");
    assert_eq!(count_chain.operation(), Some(Operation::Read));

    let mut environment = database.environment().await;
    let partner = environment
        .create(Partner::NAME, vec![FieldValues::new().with("name", "Acme")])
        .await
        .unwrap();
    let partner_id = partner.ids()[0];
    let orders = environment
        .create(
            SaleOrder::NAME,
            vec![
                FieldValues::new()
                    .with("name", "SO1")
                    .with("partner_id", partner_id)
                    .with(
                        "order_line",
                        Value::Children(vec![line("Desk", 2, 150), line("Chair", 4, 50)]),
                    ),
            ],
        )
        .await
        .unwrap();

    let trace = SaleOrder::action_confirm(&mut environment, orders.clone(), serde_json::json!({}))
        .await
        .unwrap();
    assert_eq!(trace, serde_json::json!(["sales", "sales_stock"]));
    let count = SaleOrder::order_count(&mut environment, orders.clone(), serde_json::json!({}))
        .await
        .unwrap();
    assert_eq!(count, serde_json::json!(1));

    let order = orders
        .read_as::<SaleOrder>(&mut environment)
        .await
        .unwrap()
        .remove(0);
    assert_eq!(order.id, orders.ids()[0]);
    assert_eq!(order.name, "SO1");
    assert_eq!(order.state, "sale");
    assert_eq!(order.partner_id.id(), Some(partner_id));
    assert_eq!(order.order_line.ids().len(), 2);
    assert_eq!(order.amount_untaxed, Decimal::from(500));
    assert_eq!(order.amount_total, Decimal::new(59000, 2));
    assert_eq!(order.line_count, 2);

    let delivery = orders
        .read_as::<SaleOrderDelivery>(&mut environment)
        .await
        .unwrap();
    assert_eq!(delivery[0].delivery_status, "pending");

    let lines = environment.browse(SaleOrderLine::NAME, order.order_line.ids().to_vec());
    let lines = lines
        .read_as::<SaleOrderLine>(&mut environment)
        .await
        .unwrap();
    let subtotals: Vec<Decimal> = lines.iter().map(|line| line.price_subtotal).collect();
    assert_eq!(subtotals, [Decimal::from(300), Decimal::from(200)]);
    assert!(
        lines
            .iter()
            .all(|line| line.order_id.id() == Some(order.id))
    );
}

#[tokio::test]
async fn read_as_refuses_a_struct_of_another_model() {
    let database = TestDatabase::synchronized("macros_read_as", &[&SalesModule], &["sales"]).await;
    let mut environment = database.environment().await;
    let partner = environment
        .create(Partner::NAME, vec![FieldValues::new().with("name", "Acme")])
        .await
        .unwrap();
    let error = partner
        .read_as::<SaleOrder>(&mut environment)
        .await
        .err()
        .unwrap();
    assert!(matches!(error, OrmError::Core(_)));
    assert_eq!(
        error.to_string(),
        format!(
            "validation failed: cannot read `test.partner` records as `{}`",
            <SaleOrder as TypedModel>::MODEL
        )
    );
}

#[tokio::test]
async fn without_the_bridge_the_rust_call_runs_the_original_alone() {
    let database = TestDatabase::synchronized("macros_alone", &[&SalesModule], &["sales"]).await;
    let mut environment = database.environment().await;
    let partner = environment
        .create(Partner::NAME, vec![FieldValues::new().with("name", "Acme")])
        .await
        .unwrap();
    let orders = environment
        .create(
            SaleOrder::NAME,
            vec![
                FieldValues::new()
                    .with("name", "SO1")
                    .with("partner_id", partner.ids()[0]),
            ],
        )
        .await
        .unwrap();
    let trace = SaleOrder::action_confirm(&mut environment, orders, serde_json::json!({}))
        .await
        .unwrap();
    assert_eq!(trace, serde_json::json!(["sales"]));
}
