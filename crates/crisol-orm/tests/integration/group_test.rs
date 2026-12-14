use crate::support::{SalesModule, TestDatabase};
use crisol_core::{DateGranularity, Domain, FieldValues, GroupBy, Value};
use rust_decimal::Decimal;

#[tokio::test]
async fn groups_with_counts_sums_and_empty_values_last() {
    let database = TestDatabase::synchronized("group", &[&SalesModule], &["sales"]).await;
    let mut environment = database.environment().await;
    let partners = environment
        .create(
            "test.partner",
            vec![
                FieldValues::new().with("name", "Acme").with("city", "Lima"),
                FieldValues::new().with("name", "Beta").with("city", "Lima"),
                FieldValues::new()
                    .with("name", "Gamma")
                    .with("city", "Cusco"),
                FieldValues::new().with("name", "Delta"),
                FieldValues::new()
                    .with("name", "Archived")
                    .with("city", "Lima")
                    .with("active", false),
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
                    .with("partner_id", ids[0])
                    .with(
                        "order_line",
                        Value::Children(vec![
                            FieldValues::new()
                                .with("name", "A")
                                .with("quantity", 2)
                                .with("price_unit", 50),
                        ]),
                    ),
                FieldValues::new()
                    .with("name", "SO2")
                    .with("partner_id", ids[0])
                    .with(
                        "order_line",
                        Value::Children(vec![
                            FieldValues::new()
                                .with("name", "B")
                                .with("quantity", 1)
                                .with("price_unit", 30),
                        ]),
                    ),
                FieldValues::new()
                    .with("name", "SO3")
                    .with("partner_id", ids[2]),
            ],
        )
        .await
        .unwrap();

    let by_city = environment
        .read_group("test.partner", &Domain::all(), &GroupBy::field("city"), &[])
        .await
        .unwrap();
    let summary: Vec<(Value, i64)> = by_city
        .iter()
        .map(|group| (group.value.clone(), group.count))
        .collect();
    assert_eq!(
        summary,
        vec![
            (Value::from("Cusco"), 1),
            (Value::from("Lima"), 2),
            (Value::Null, 1)
        ]
    );

    let by_partner = environment
        .read_group(
            "sale.order",
            &Domain::all(),
            &GroupBy::field("partner_id"),
            &["amount_untaxed", "line_count"],
        )
        .await
        .unwrap();
    let acme = by_partner
        .iter()
        .find(|group| group.value == Value::Integer(ids[0]))
        .unwrap();
    assert_eq!(acme.count, 2);
    assert_eq!(
        acme.sums["amount_untaxed"].as_decimal(),
        Some(Decimal::from(130))
    );
    assert_eq!(acme.sums["line_count"], Value::Integer(2));

    let by_month = environment
        .read_group(
            "sale.order",
            &Domain::all(),
            &GroupBy::period("create_date", DateGranularity::Year),
            &[],
        )
        .await
        .unwrap();
    assert_eq!(by_month.len(), 1);
    assert!(
        environment
            .read_group(
                "test.partner",
                &Domain::all(),
                &GroupBy::field("child_ids"),
                &[]
            )
            .await
            .is_err()
    );
}

#[tokio::test]
async fn combinations_group_by_several_fields_or_none() {
    let database =
        TestDatabase::synchronized("group_combinations", &[&SalesModule], &["sales"]).await;
    let mut environment = database.environment().await;
    environment
        .create(
            "test.partner",
            vec![
                FieldValues::new().with("name", "Acme").with("city", "Lima"),
                FieldValues::new().with("name", "Acme").with("city", "Lima"),
                FieldValues::new().with("name", "Beta").with("city", "Lima"),
                FieldValues::new()
                    .with("name", "Acme")
                    .with("city", "Cusco"),
            ],
        )
        .await
        .unwrap();
    let combinations = environment
        .read_group_combinations(
            "test.partner",
            &Domain::all(),
            &[GroupBy::field("city"), GroupBy::field("name")],
            &[],
        )
        .await
        .unwrap();
    let found: Vec<(Vec<Value>, i64)> = combinations
        .into_iter()
        .map(|combination| (combination.values, combination.count))
        .collect();
    assert_eq!(
        found,
        vec![
            (vec![Value::from("Cusco"), Value::from("Acme")], 1),
            (vec![Value::from("Lima"), Value::from("Acme")], 2),
            (vec![Value::from("Lima"), Value::from("Beta")], 1),
        ]
    );
    let total = environment
        .read_group_combinations("test.partner", &Domain::all(), &[], &[])
        .await
        .unwrap();
    assert_eq!(total.len(), 1);
    assert!(total[0].values.is_empty());
    assert_eq!(total[0].count, 4);
}
