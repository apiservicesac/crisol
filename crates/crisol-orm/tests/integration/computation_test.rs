use crate::support::{SalesModule, TestDatabase};
use crisol_core::{FieldValues, Value};
use crisol_orm::Environment;
use rust_decimal::Decimal;

fn line(name: &str, quantity: i64, price: i64) -> FieldValues {
    FieldValues::new()
        .with("name", name)
        .with("quantity", quantity)
        .with("price_unit", price)
}

async fn totals(environment: &mut Environment, order_id: i64) -> (Value, Value, Value) {
    let rows = environment
        .browse("sale.order", vec![order_id])
        .read(
            environment,
            &["amount_untaxed", "amount_total", "line_count"],
        )
        .await
        .unwrap();
    let row = &rows[0];
    (
        row.get("amount_untaxed").unwrap().clone(),
        row.get("amount_total").unwrap().clone(),
        row.get("line_count").unwrap().clone(),
    )
}

fn money(units: i64, cents: u32) -> Value {
    Value::Decimal(Decimal::new(units * 100 + i64::from(cents), 2))
}

#[tokio::test]
async fn nested_create_computes_lines_and_aggregates_with_a_query_budget() {
    let database = TestDatabase::synchronized("compute_create", &[&SalesModule], &["sales"]).await;
    let mut environment = database.environment().await;
    let partner = environment
        .create(
            "test.partner",
            vec![FieldValues::new().with("name", "Acme")],
        )
        .await
        .unwrap();
    let before = environment.query_count();
    let order = FieldValues::new()
        .with("name", "SO1")
        .with("partner_id", partner.ids()[0])
        .with(
            "order_line",
            Value::Children(vec![line("Desk", 2, 150), line("Chair", 4, 50)]),
        );
    let orders = environment.create("sale.order", vec![order]).await.unwrap();
    let spent = environment.query_count() - before;
    assert!(
        spent <= 6,
        "creating an order with lines used {spent} queries"
    );
    let (untaxed, total, count) = totals(&mut environment, orders.ids()[0]).await;
    assert_eq!(untaxed.as_decimal(), Some(Decimal::from(500)));
    assert_eq!(total, money(590, 0));
    assert_eq!(count, Value::Integer(2));
}

#[tokio::test]
async fn editing_moving_and_deleting_lines_keeps_totals_right() {
    let database = TestDatabase::synchronized("compute_write", &[&SalesModule], &["sales"]).await;
    let mut environment = database.environment().await;
    let partner = environment
        .create(
            "test.partner",
            vec![FieldValues::new().with("name", "Acme")],
        )
        .await
        .unwrap();
    let partner_id = partner.ids()[0];
    let orders = environment
        .create(
            "sale.order",
            vec![
                FieldValues::new()
                    .with("name", "SO1")
                    .with("partner_id", partner_id)
                    .with(
                        "order_line",
                        Value::Children(vec![line("A", 1, 100), line("B", 1, 10)]),
                    ),
                FieldValues::new()
                    .with("name", "SO2")
                    .with("partner_id", partner_id),
            ],
        )
        .await
        .unwrap();
    let (first, second) = (orders.ids()[0], orders.ids()[1]);
    let lines = environment
        .browse("sale.order", vec![first])
        .read(&mut environment, &["order_line"])
        .await
        .unwrap();
    let Some(Value::Ids(line_ids)) = lines[0].get("order_line").cloned() else {
        panic!("lines expected")
    };

    environment
        .browse("sale.order.line", vec![line_ids[0]])
        .write(&mut environment, FieldValues::new().with("quantity", 3))
        .await
        .unwrap();
    assert_eq!(
        totals(&mut environment, first).await.0.as_decimal(),
        Some(Decimal::from(310))
    );

    environment
        .browse("sale.order.line", vec![line_ids[1]])
        .write(
            &mut environment,
            FieldValues::new().with("order_id", second),
        )
        .await
        .unwrap();
    assert_eq!(
        totals(&mut environment, first).await.0.as_decimal(),
        Some(Decimal::from(300))
    );
    let (second_untaxed, second_total, second_count) = totals(&mut environment, second).await;
    assert_eq!(
        (second_untaxed.as_decimal(), second_total, second_count),
        (Some(Decimal::from(10)), money(11, 80), Value::Integer(1))
    );

    environment
        .browse("sale.order.line", vec![line_ids[0]])
        .unlink(&mut environment)
        .await
        .unwrap();
    let (untaxed, total, count) = totals(&mut environment, first).await;
    assert_eq!(
        (untaxed.as_decimal(), total.as_decimal(), count),
        (Some(Decimal::ZERO), Some(Decimal::ZERO), Value::Integer(0))
    );
}
