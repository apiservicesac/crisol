mod support;

use crisol_core::{Domain, DomainOperator, FieldValues, Value};
use crisol_orm::SearchOptions;
use serde_json::json;
use support::BaseDatabase;

async fn first_id(environment: &mut crisol_orm::Environment, model: &str, domain: Domain) -> i64 {
    environment
        .search(model, &domain, &SearchOptions::new().limit(1))
        .await
        .unwrap()
        .ids()[0]
}

#[tokio::test]
async fn explain_access_answers_with_the_deciding_permissions_first() {
    let database = BaseDatabase::create("base_access_explain").await;
    let mut environment = database.environment().await;
    let admin = first_id(
        &mut environment,
        "res.users",
        Domain::condition("login", DomainOperator::Equal, json!("admin")),
    )
    .await;
    let partner_model = first_id(
        &mut environment,
        "ir.model",
        Domain::condition("model", DomainOperator::Equal, json!("res.partner")),
    )
    .await;
    let wizard = environment
        .create(
            "crisol.access.explain",
            vec![
                FieldValues::new()
                    .with("user_id", admin)
                    .with("model_id", partner_model)
                    .with("operation", "write"),
            ],
        )
        .await
        .unwrap();
    let action = wizard
        .call(&mut environment, "action_explain", json!({}))
        .await
        .unwrap();
    assert_eq!(
        action["res_id"],
        json!(wizard.ids()[0]),
        "the wizard shows again"
    );
    assert_eq!(action["target"], "new");

    let result = wizard
        .read(&mut environment, &["decision", "reason", "line_ids"])
        .await
        .unwrap()
        .remove(0);
    assert_eq!(result.get("decision"), Some(&Value::from("allowed")));
    assert_eq!(result.get("reason"), Some(&Value::from("granted")));
    let Some(Value::Ids(line_ids)) = result.get("line_ids") else {
        panic!("lines expected");
    };
    let lines = environment
        .browse("crisol.access.explain.line", line_ids.clone())
        .read(&mut environment, &["decides", "sequence"])
        .await
        .unwrap();
    assert!(!lines.is_empty());
    assert_eq!(
        lines[0].get("decides"),
        Some(&Value::Boolean(true)),
        "a deciding permission comes first"
    );

    wizard
        .call(&mut environment, "action_explain", json!({}))
        .await
        .unwrap();
    let again = wizard.read(&mut environment, &["line_ids"]).await.unwrap();
    assert_eq!(
        again[0].get("line_ids"),
        Some(&Value::Ids(
            environment
                .search(
                    "crisol.access.explain.line",
                    &Domain::condition("explain_id", DomainOperator::Equal, json!(wizard.ids()[0])),
                    &SearchOptions::new(),
                )
                .await
                .unwrap()
                .ids()
                .to_vec()
        )),
        "explaining again replaces the lines"
    );
}

#[tokio::test]
async fn see_as_this_user_answers_the_client_action_with_the_user() {
    let database = BaseDatabase::create("base_see_as_user").await;
    let mut environment = database.environment().await;
    let admin = first_id(
        &mut environment,
        "res.users",
        Domain::condition("login", DomainOperator::Equal, json!("admin")),
    )
    .await;
    let action = environment
        .browse("res.users", vec![admin])
        .call(&mut environment, "action_see_as", json!({}))
        .await
        .unwrap();
    assert_eq!(action["type"], "ir.actions.client");
    assert_eq!(action["tag"], "see_as_user");
    assert_eq!(action["params"]["user_id"], json!(admin));
}
