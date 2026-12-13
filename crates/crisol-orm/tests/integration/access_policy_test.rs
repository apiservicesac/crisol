use std::sync::Arc;

use crate::support::{FixedPolicy, SalesModule, TestDatabase};
use crisol_core::{Domain, FieldValues, GroupBy, Value};
use crisol_orm::{Operation, OrmError, SearchOptions};
use serde_json::json;

#[tokio::test]
async fn an_access_policy_filters_searches_and_guards_every_operation() {
    let database = TestDatabase::synchronized("access_policy", &[&SalesModule], &["sales"]).await;
    let mut environment = database.environment().await;
    let partners = environment
        .create(
            "test.partner",
            vec![
                FieldValues::new()
                    .with("name", "Lima one")
                    .with("city", "Lima"),
                FieldValues::new()
                    .with("name", "Lima two")
                    .with("city", "Lima"),
                FieldValues::new()
                    .with("name", "Cusco")
                    .with("city", "Cusco"),
            ],
        )
        .await
        .unwrap();
    environment.commit().await.unwrap();
    let (lima, other_lima, cusco) = (partners.ids()[0], partners.ids()[1], partners.ids()[2]);
    let policy = Arc::new(FixedPolicy {
        city: "Lima".to_owned(),
    });
    let mut scoped = database.environment().await.with_access_policy(policy);

    let found = scoped
        .search("test.partner", &Domain::all(), &SearchOptions::new())
        .await
        .unwrap();
    assert_eq!(found.ids(), [lima, other_lima]);
    assert_eq!(
        scoped
            .search_count("test.partner", &Domain::all(), &SearchOptions::new())
            .await
            .unwrap(),
        2
    );
    let groups = scoped
        .read_group("test.partner", &Domain::all(), &GroupBy::field("city"), &[])
        .await
        .unwrap();
    assert_eq!(groups.len(), 1);

    let records = scoped
        .browse("test.partner", vec![lima])
        .read(&mut scoped, &[])
        .await
        .unwrap();
    assert!(records[0].get("name").is_some());
    assert!(
        records[0].get("active").is_none(),
        "hidden fields are left out"
    );
    let denied = scoped
        .browse("test.partner", vec![lima, cusco])
        .read(&mut scoped, &["name"])
        .await
        .unwrap_err();
    assert!(
        matches!(denied, OrmError::AccessDenied { ref ids, .. } if ids == &vec![cusco]),
        "{denied}"
    );
    let hidden_search = Domain::equal("active", json!(true));
    assert!(matches!(
        scoped
            .search("test.partner", &hidden_search, &SearchOptions::new())
            .await,
        Err(OrmError::FieldAccessDenied { .. })
    ));
    assert!(matches!(
        scoped
            .browse("test.partner", vec![lima])
            .write(&mut scoped, FieldValues::new().with("city", "Cusco"))
            .await,
        Err(OrmError::FieldAccessDenied { .. })
    ));
    assert!(matches!(
        scoped
            .create("test.partner", vec![FieldValues::new().with("name", "New")])
            .await,
        Err(OrmError::OperationDenied { ref operation, .. }) if operation == &Operation::Create
    ));
    assert!(matches!(
        scoped
            .browse("test.partner", vec![cusco])
            .unlink(&mut scoped)
            .await,
        Err(OrmError::AccessDenied { .. })
    ));
    let names = scoped
        .display_names("test.partner", &[cusco])
        .await
        .unwrap();
    assert_eq!(
        names[&cusco], "Cusco",
        "display names are read as the superuser"
    );

    scoped
        .as_superuser(async |environment| {
            let everything = environment
                .search("test.partner", &Domain::all(), &SearchOptions::new())
                .await
                .unwrap();
            assert_eq!(everything.len(), 3);
            environment
                .browse("test.partner", vec![cusco])
                .write(environment, FieldValues::new().with("city", "Lima"))
                .await
                .unwrap();
        })
        .await;
    let records = scoped
        .browse("test.partner", vec![cusco])
        .read(&mut scoped, &["city"])
        .await
        .unwrap();
    assert_eq!(records[0].get("city"), Some(&Value::from("Lima")));
}

#[tokio::test]
async fn reads_under_a_policy_keep_their_query_budget() {
    let database =
        TestDatabase::synchronized("access_policy_budget", &[&SalesModule], &["sales"]).await;
    let mut environment = database.environment().await;
    let partners = environment
        .create(
            "test.partner",
            vec![FieldValues::new().with("name", "Lima").with("city", "Lima")],
        )
        .await
        .unwrap();
    environment.commit().await.unwrap();
    let policy = Arc::new(FixedPolicy {
        city: "Lima".to_owned(),
    });
    let mut scoped = database.environment().await.with_access_policy(policy);
    let before = scoped.query_count();
    scoped
        .search("test.partner", &Domain::all(), &SearchOptions::new())
        .await
        .unwrap();
    assert!(
        scoped.query_count() - before <= 1,
        "the rule is part of the search"
    );
    let before = scoped.query_count();
    partners.read(&mut scoped, &["name"]).await.unwrap();
    assert!(
        scoped.query_count() - before <= 1,
        "the read checks the rule in its own SELECT"
    );
}
