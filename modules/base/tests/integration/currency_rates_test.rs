use crisol_core::{Domain, FieldValues, Value};
use crisol_module_base::BaseModule;
use crisol_orm::{Environment, SearchOptions};
use crisol_testkit::TestDatabase;
use rust_decimal::Decimal;
use serde_json::json;

async fn find(environment: &mut Environment, model: &str, field_name: &str, value: &str) -> i64 {
    let domain = Domain::equal(field_name, json!(value));
    environment
        .search(
            model,
            &domain,
            &SearchOptions::new().include_archived().limit(1),
        )
        .await
        .unwrap()
        .ids()[0]
}

async fn rates(environment: &mut Environment, id: i64) -> (Decimal, Decimal, Decimal) {
    let row = environment
        .browse("res.currency.rate", vec![id])
        .read(
            environment,
            &["rate", "company_rate", "inverse_company_rate"],
        )
        .await
        .unwrap()
        .remove(0);
    let decimal = |name: &str| row.get(name).and_then(Value::as_decimal).unwrap();
    (
        decimal("rate"),
        decimal("company_rate"),
        decimal("inverse_company_rate"),
    )
}

/// A company in soles (3.75 per dollar), the environment working in it.
async fn company_in_soles(database: &TestDatabase) -> (Environment, i64) {
    let mut environment = database.environment().await;
    let company = environment
        .search(
            "res.company",
            &Domain::all(),
            &SearchOptions::new().limit(1),
        )
        .await
        .unwrap()
        .ids()[0];
    let soles = find(&mut environment, "res.currency", "name", "PEN").await;
    environment
        .browse("res.currency", vec![soles])
        .write(&mut environment, FieldValues::new().with("active", true))
        .await
        .unwrap();
    environment
        .browse("res.company", vec![company])
        .write(
            &mut environment,
            FieldValues::new().with("currency_id", soles),
        )
        .await
        .unwrap();
    environment
        .create(
            "res.currency.rate",
            vec![
                FieldValues::new()
                    .with("name", "2026-01-01")
                    .with("currency_id", soles)
                    .with("rate", Decimal::new(375, 2)),
            ],
        )
        .await
        .unwrap();
    (
        environment.with_context(|context| context.with_company(company)),
        company,
    )
}

#[tokio::test]
async fn company_rates_are_relative_to_the_company_currency_and_writable_both_ways() {
    let database = TestDatabase::with_modules("base_company_rates", &[&BaseModule]).await;
    let (mut environment, _) = company_in_soles(&database).await;
    let euro = find(&mut environment, "res.currency", "name", "EUR").await;
    let rate = environment
        .create(
            "res.currency.rate",
            vec![
                FieldValues::new()
                    .with("name", "2026-01-01")
                    .with("currency_id", euro)
                    .with("rate", Decimal::new(9, 1)),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    assert_eq!(
        rates(&mut environment, rate).await,
        (
            Decimal::new(9, 1),
            Decimal::new(24, 2),
            Decimal::new(4166666666667, 12)
        ),
        "0.9 € per dollar and 3.75 soles per dollar: 0.24 € per sol"
    );

    environment
        .browse("res.currency.rate", vec![rate])
        .write(
            &mut environment,
            FieldValues::new().with("company_rate", Decimal::new(5, 1)),
        )
        .await
        .unwrap();
    assert_eq!(
        rates(&mut environment, rate).await,
        (
            Decimal::new(1875, 3),
            Decimal::new(5, 1),
            Decimal::new(2, 0)
        )
    );

    environment
        .browse("res.currency.rate", vec![rate])
        .write(
            &mut environment,
            FieldValues::new().with("inverse_company_rate", Decimal::new(4, 0)),
        )
        .await
        .unwrap();
    assert_eq!(
        rates(&mut environment, rate).await,
        (
            Decimal::new(9375, 4),
            Decimal::new(25, 2),
            Decimal::new(4, 0)
        ),
        "4 soles per euro: 0.25 € per sol, 0.9375 € per dollar"
    );

    let changes = environment
        .onchange(
            "res.currency.rate",
            FieldValues::new()
                .with("currency_id", euro)
                .with("inverse_company_rate", Decimal::new(5, 0)),
            Some("inverse_company_rate"),
        )
        .await
        .unwrap();
    assert_eq!(
        (
            changes.get("company_rate").and_then(Value::as_decimal),
            changes.get("rate").and_then(Value::as_decimal)
        ),
        (Some(Decimal::new(2, 1)), Some(Decimal::new(75, 2))),
        "a form shows the company rate and the technical rate at once"
    );
}

#[tokio::test]
async fn currencies_show_their_rate_against_the_company_currency_and_its_date() {
    let database = TestDatabase::with_modules("base_currency_current_rate", &[&BaseModule]).await;
    let (mut environment, _) = company_in_soles(&database).await;
    let euro = find(&mut environment, "res.currency", "name", "EUR").await;
    let soles = find(&mut environment, "res.currency", "name", "PEN").await;
    environment
        .create(
            "res.currency.rate",
            vec![
                FieldValues::new()
                    .with("name", "2026-01-01")
                    .with("currency_id", euro)
                    .with("rate", Decimal::new(9, 1)),
                FieldValues::new()
                    .with("name", "2099-01-01")
                    .with("currency_id", euro)
                    .with("rate", Decimal::new(5, 1)),
            ],
        )
        .await
        .unwrap();
    let rows = environment
        .browse("res.currency", vec![euro, soles])
        .read(
            &mut environment,
            &[
                "rate",
                "inverse_rate",
                "date",
                "is_current_company_currency",
            ],
        )
        .await
        .unwrap();
    assert_eq!(
        rows[0].get("rate").and_then(Value::as_decimal),
        Some(Decimal::new(24, 2)),
        "today's rate, not a future one"
    );
    assert_eq!(
        rows[0].get("inverse_rate").and_then(Value::as_decimal),
        Some(Decimal::new(4166666666667, 12))
    );
    assert_eq!(
        rows[0].get("date").map(Value::to_json),
        Some(json!("2099-01-01")),
        "the day of the latest rate"
    );
    assert_eq!(
        (
            rows[0].get("is_current_company_currency"),
            rows[1].get("is_current_company_currency"),
            rows[1].get("rate").and_then(Value::as_decimal)
        ),
        (
            Some(&Value::Boolean(false)),
            Some(&Value::Boolean(true)),
            Some(Decimal::ONE)
        )
    );
}
