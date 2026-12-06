mod support;

use crisol_core::{Domain, DomainOperator, FieldValues, Value};
use crisol_orm::SearchOptions;
use serde_json::json;
use support::BaseDatabase;

#[tokio::test]
async fn field_access_entries_are_listed_on_their_field() {
    let database = BaseDatabase::create("base_field_access_link").await;
    let mut environment = database.environment().await;
    let vat = environment
        .search(
            "ir.model.fields",
            &Domain::condition("model", DomainOperator::Equal, json!("res.partner")).and(
                Domain::condition("name", DomainOperator::Equal, json!("vat")),
            ),
            &SearchOptions::new(),
        )
        .await
        .unwrap()
        .ids()[0];
    let entry = environment
        .create(
            "crisol.field.access",
            vec![
                FieldValues::new()
                    .with("model", "res.partner")
                    .with("field", "vat")
                    .with("level", "readonly"),
            ],
        )
        .await
        .unwrap();
    let rows = entry.read(&mut environment, &["field_id"]).await.unwrap();
    assert_eq!(
        rows[0].get("field_id").and_then(Value::as_integer),
        Some(vat),
        "the entry points at its field"
    );
    let field = environment
        .browse("ir.model.fields", vec![vat])
        .read(&mut environment, &["access_ids"])
        .await
        .unwrap();
    assert_eq!(
        field[0].get("access_ids"),
        Some(&Value::Ids(entry.ids().to_vec()))
    );
}
