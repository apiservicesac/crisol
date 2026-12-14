use crisol_core::{FieldValues, Value};
use crisol_module_analytic::AnalyticModule;
use crisol_module_base::BaseModule;
use crisol_module_bus::BusModule;
use crisol_module_mail::MailModule;
use crisol_module_uom::UomModule;
use crisol_orm::Environment;
use crisol_testkit::TestDatabase;
use rust_decimal::Decimal;

pub async fn database(label: &str) -> (TestDatabase, Environment) {
    let database = TestDatabase::with_modules(
        label,
        &[
            &BaseModule,
            &BusModule,
            &MailModule,
            &UomModule,
            &AnalyticModule,
        ],
    )
    .await;
    let environment = database.company_environment().await;
    (database, environment)
}

pub async fn create(environment: &mut Environment, model: &str, values: FieldValues) -> i64 {
    environment.create(model, vec![values]).await.unwrap().ids()[0]
}

async fn field(environment: &mut Environment, model: &str, id: i64, name: &str) -> Option<Value> {
    environment
        .browse(model, vec![id])
        .read(environment, &[name])
        .await
        .unwrap()[0]
        .get(name)
        .cloned()
}

#[tokio::test]
async fn plans_know_their_root_and_full_name() {
    let (_database, mut environment) = database("analytic_plans").await;
    let departments = create(
        &mut environment,
        "account.analytic.plan",
        FieldValues::new().with("name", "Departamentos"),
    )
    .await;
    let sales = create(
        &mut environment,
        "account.analytic.plan",
        FieldValues::new()
            .with("name", "Ventas")
            .with("parent_id", departments),
    )
    .await;
    assert_eq!(
        field(
            &mut environment,
            "account.analytic.plan",
            sales,
            "complete_name"
        )
        .await,
        Some(Value::from("Departamentos / Ventas"))
    );
    assert_eq!(
        field(&mut environment, "account.analytic.plan", sales, "root_id")
            .await
            .and_then(|value| value.as_integer()),
        Some(departments)
    );

    let account = create(
        &mut environment,
        "account.analytic.account",
        FieldValues::new()
            .with("name", "Tienda Centro")
            .with("plan_id", sales),
    )
    .await;
    assert_eq!(
        field(
            &mut environment,
            "account.analytic.account",
            account,
            "root_plan_id"
        )
        .await
        .and_then(|value| value.as_integer()),
        Some(departments),
        "an account belongs to the root of its plan"
    );
}

#[tokio::test]
async fn accounts_add_up_their_lines() {
    let (_database, mut environment) = database("analytic_balances").await;
    let projects = create(
        &mut environment,
        "account.analytic.plan",
        FieldValues::new().with("name", "Proyectos"),
    )
    .await;
    let account = create(
        &mut environment,
        "account.analytic.account",
        FieldValues::new()
            .with("name", "Obra Norte")
            .with("plan_id", projects),
    )
    .await;
    for (name, amount) in [
        ("Venta", Decimal::new(150000, 2)),
        ("Materiales", Decimal::new(-40050, 2)),
        ("Mano de obra", Decimal::new(-30000, 2)),
    ] {
        create(
            &mut environment,
            "account.analytic.line",
            FieldValues::new()
                .with("name", name)
                .with("account_id", account)
                .with("amount", Value::Decimal(amount)),
        )
        .await;
    }
    let read = |name: &'static str| name;
    let balance = field(
        &mut environment,
        "account.analytic.account",
        account,
        read("balance"),
    )
    .await;
    let debit = field(
        &mut environment,
        "account.analytic.account",
        account,
        read("debit"),
    )
    .await;
    let credit = field(
        &mut environment,
        "account.analytic.account",
        account,
        read("credit"),
    )
    .await;
    assert_eq!(credit, Some(Value::Decimal(Decimal::new(150000, 2))));
    assert_eq!(debit, Some(Value::Decimal(Decimal::new(70050, 2))));
    assert_eq!(balance, Some(Value::Decimal(Decimal::new(79950, 2))));
}
