use crisol_core::{FieldValues, Value};
use crisol_module_base::BaseModule;
use crisol_module_base::services::DefaultValues;
use crisol_testkit::TestDatabase;
use serde_json::json;

async fn new_partner_city(environment: &mut crisol_orm::Environment) -> Option<Value> {
    let created = environment
        .create("res.partner", vec![FieldValues::new().with("name", "Ana")])
        .await
        .unwrap();
    created
        .read(environment, &["city"])
        .await
        .unwrap()
        .remove(0)
        .get("city")
        .cloned()
}

#[tokio::test]
async fn stored_defaults_apply_by_user_then_company_then_everyone() {
    let database = TestDatabase::with_modules("base_default_values", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let admin = environment
        .search(
            "res.users",
            &crisol_core::Domain::all(),
            &crisol_orm::SearchOptions::new().limit(1),
        )
        .await
        .unwrap()
        .ids()[0];
    let company = environment
        .search(
            "res.company",
            &crisol_core::Domain::all(),
            &crisol_orm::SearchOptions::new().limit(1),
        )
        .await
        .unwrap()
        .ids()[0];
    DefaultValues::set(
        &mut environment,
        "res.partner",
        "city",
        &json!("Lima"),
        None,
        None,
    )
    .await
    .unwrap();
    DefaultValues::set(
        &mut environment,
        "res.partner",
        "city",
        &json!("Cusco"),
        None,
        Some(company),
    )
    .await
    .unwrap();
    assert_eq!(
        DefaultValues::get(&mut environment, "res.partner", "city", None, Some(company))
            .await
            .unwrap(),
        Some(json!("Cusco"))
    );
    assert!(
        DefaultValues::set(
            &mut environment,
            "res.partner",
            "nope",
            &json!(1),
            None,
            None
        )
        .await
        .is_err()
    );
    assert!(
        DefaultValues::set(
            &mut environment,
            "res.partner",
            "is_company",
            &json!("x"),
            None,
            None
        )
        .await
        .is_err()
    );
    environment.commit().await.unwrap();

    let mut environment = database.environment().await;
    assert_eq!(
        new_partner_city(&mut environment).await,
        Some(Value::from("Lima"))
    );
    let mut environment = database
        .environment()
        .await
        .with_context(|context| context.with_user(admin).with_companies(vec![company]));
    assert_eq!(
        new_partner_city(&mut environment).await,
        Some(Value::from("Cusco"))
    );
    DefaultValues::set(
        &mut environment,
        "res.partner",
        "city",
        &json!("Arequipa"),
        Some(admin),
        Some(company),
    )
    .await
    .unwrap();
    assert_eq!(
        new_partner_city(&mut environment).await,
        Some(Value::from("Arequipa"))
    );
}
