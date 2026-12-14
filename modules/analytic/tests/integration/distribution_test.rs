use crisol_core::{ExternalIdentifier, FieldValues, Value};
use crisol_module_analytic::services::DistributionCheck;
use crisol_orm::Environment;
use serde_json::json;

use crate::analytic_test::{create, database};

async fn account(environment: &mut Environment, plan: i64, name: &str) -> i64 {
    create(
        environment,
        "account.analytic.account",
        FieldValues::new().with("name", name).with("plan_id", plan),
    )
    .await
}

#[tokio::test]
async fn distributions_only_name_existing_accounts() {
    let (_database, mut environment) = database("analytic_distribution_check").await;
    let projects = environment
        .reference(&ExternalIdentifier::from_static(
            "analytic.analytic_plan_projects",
        ))
        .await
        .unwrap();
    let north = account(&mut environment, projects, "Obra Norte").await;
    let south = account(&mut environment, projects, "Obra Sur").await;
    let distribution = json!({north.to_string(): 60.0, south.to_string(): 40.0});
    let model = create(
        &mut environment,
        "account.analytic.distribution.model",
        FieldValues::new().with("analytic_distribution", Value::Json(distribution)),
    )
    .await;
    let unknown = environment
        .browse("account.analytic.distribution.model", vec![model])
        .write(
            &mut environment,
            FieldValues::new().with(
                "analytic_distribution",
                Value::Json(json!({"999999": 100.0})),
            ),
        )
        .await;
    assert!(unknown.is_err(), "an unknown account is refused");
    let malformed = environment
        .browse("account.analytic.distribution.model", vec![model])
        .write(
            &mut environment,
            FieldValues::new().with("analytic_distribution", Value::Json(json!({"Obra": 100.0}))),
        )
        .await;
    assert!(malformed.is_err(), "keys must be account ids");
}

#[tokio::test]
async fn mandatory_plans_need_the_whole_amount() {
    let (_database, mut environment) = database("analytic_mandatory").await;
    let departments = create(
        &mut environment,
        "account.analytic.plan",
        FieldValues::new()
            .with("name", "Departamentos")
            .with("default_applicability", "mandatory"),
    )
    .await;
    let sales = account(&mut environment, departments, "Ventas").await;
    let support = account(&mut environment, departments, "Soporte").await;
    let half = json!({sales.to_string(): 50.0});
    assert!(
        DistributionCheck::require_mandatory_plans(&mut environment, &half, "general", None)
            .await
            .is_err()
    );
    let whole = json!({sales.to_string(): 50.0, support.to_string(): 50.0});
    DistributionCheck::require_mandatory_plans(&mut environment, &whole, "general", None)
        .await
        .unwrap();

    create(
        &mut environment,
        "account.analytic.applicability",
        FieldValues::new()
            .with("analytic_plan_id", departments)
            .with("business_domain", "general")
            .with("applicability", "optional"),
    )
    .await;
    DistributionCheck::require_mandatory_plans(&mut environment, &half, "general", None)
        .await
        .expect("an applicability rule overrides the plan's default");
}

#[tokio::test]
async fn distribution_models_merge_one_distribution_per_plan() {
    let (_database, mut environment) = database("analytic_models").await;
    let projects = environment
        .reference(&ExternalIdentifier::from_static(
            "analytic.analytic_plan_projects",
        ))
        .await
        .unwrap();
    let regions = create(
        &mut environment,
        "account.analytic.plan",
        FieldValues::new().with("name", "Regiones"),
    )
    .await;
    let north = account(&mut environment, projects, "Obra Norte").await;
    let south = account(&mut environment, projects, "Obra Sur").await;
    let lima = account(&mut environment, regions, "Lima").await;
    let customer = create(
        &mut environment,
        "res.partner",
        FieldValues::new().with("name", "Constructora Andina"),
    )
    .await;
    let other = create(
        &mut environment,
        "res.partner",
        FieldValues::new().with("name", "Otro cliente"),
    )
    .await;
    let model = |distribution: serde_json::Value| {
        FieldValues::new().with("analytic_distribution", Value::Json(distribution))
    };
    create(
        &mut environment,
        "account.analytic.distribution.model",
        model(json!({north.to_string(): 100.0}))
            .with("partner_id", customer)
            .with("sequence", 1),
    )
    .await;
    create(
        &mut environment,
        "account.analytic.distribution.model",
        model(json!({south.to_string(): 100.0})).with("sequence", 2),
    )
    .await;
    create(
        &mut environment,
        "account.analytic.distribution.model",
        model(json!({lima.to_string(): 100.0})).with("sequence", 3),
    )
    .await;

    let get = async |environment: &mut Environment, partner: i64| {
        environment
            .browse("account.analytic.distribution.model", Vec::new())
            .call(
                environment,
                "get_distribution",
                json!({"partner_id": partner}),
            )
            .await
            .unwrap()
    };
    assert_eq!(
        get(&mut environment, customer).await,
        json!({north.to_string(): 100.0, lima.to_string(): 100.0})
    );
    assert_eq!(
        get(&mut environment, other).await,
        json!({south.to_string(): 100.0, lima.to_string(): 100.0})
    );
}
