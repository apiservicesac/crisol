use crisol_core::{Domain, DomainOperator, FieldValues, Value};
use crisol_module_base::BaseModule;
use crisol_module_base::services::XmlReferences;
use crisol_module_mail::MailModule;
use crisol_module_phone_validation::PhoneValidationModule;
use crisol_orm::{Environment, SearchOptions};
use crisol_testkit::TestDatabase;
use serde_json::json;

async fn database(label: &str) -> (TestDatabase, Environment) {
    let database = TestDatabase::installed_from_template(
        "phone_validation",
        label,
        &[&BaseModule, &MailModule, &PhoneValidationModule],
        &["phone_validation"],
    )
    .await;
    let environment = database
        .environment()
        .await
        .with_companies(vec![1])
        .with_company(1);
    (database, environment)
}

async fn country(environment: &mut Environment, xml_id: &str) -> i64 {
    XmlReferences::record_id(environment, xml_id).await.unwrap()
}

async fn sanitized(environment: &mut Environment, partner_id: i64) -> Value {
    environment
        .browse("res.partner", vec![partner_id])
        .read(environment, &["phone_sanitized"])
        .await
        .unwrap()[0]
        .get("phone_sanitized")
        .cloned()
        .unwrap_or(Value::Null)
}

#[tokio::test]
async fn contacts_keep_their_phone_sanitized_for_their_country() {
    let (_database, mut environment) = database("phone_sanitized").await;
    let peru = country(&mut environment, "base.pe").await;
    let partners = environment
        .create(
            "res.partner",
            vec![
                FieldValues::new()
                    .with("name", "Ana")
                    .with("phone", "987 654 321")
                    .with("country_id", peru),
                FieldValues::new()
                    .with("name", "Bea")
                    .with("phone", "987 654 321"),
                FieldValues::new()
                    .with("name", "Carl")
                    .with("phone", "+32 485 11 22 33"),
            ],
        )
        .await
        .unwrap();
    let ids = partners.ids().to_vec();
    assert_eq!(
        sanitized(&mut environment, ids[0]).await,
        Value::from("+51987654321")
    );
    assert_eq!(
        sanitized(&mut environment, ids[1]).await,
        Value::Null,
        "no country on the contact nor on the company"
    );
    assert_eq!(
        sanitized(&mut environment, ids[2]).await,
        Value::from("+32485112233")
    );

    let company_partner = environment
        .browse("res.company", vec![1])
        .read(&mut environment, &["partner_id"])
        .await
        .unwrap()[0]
        .get("partner_id")
        .and_then(Value::as_integer)
        .unwrap();
    environment
        .browse("res.partner", vec![company_partner])
        .write(
            &mut environment,
            FieldValues::new().with("country_id", peru),
        )
        .await
        .unwrap();
    environment
        .browse("res.partner", vec![ids[1]])
        .write(
            &mut environment,
            FieldValues::new().with("phone", "987-654-321"),
        )
        .await
        .unwrap();
    assert_eq!(
        sanitized(&mut environment, ids[1]).await,
        Value::from("+51987654321"),
        "the company's country when the contact has none"
    );
}

#[tokio::test]
async fn a_form_writes_the_phone_in_the_international_format() {
    let (_database, mut environment) = database("phone_onchange").await;
    let peru = country(&mut environment, "base.pe").await;
    let changed = environment
        .onchange(
            "res.partner",
            FieldValues::new()
                .with("name", "Ana")
                .with("phone", "987654321")
                .with("country_id", peru),
            Some("phone"),
        )
        .await
        .unwrap();
    assert_eq!(changed.get("phone"), Some(&Value::from("+51 987 654 321")));
    assert_eq!(
        changed.get("phone_sanitized"),
        Some(&Value::from("+51987654321"))
    );
    let kept = environment
        .onchange(
            "res.partner",
            FieldValues::new().with("name", "Ana").with("phone", "12"),
            Some("phone"),
        )
        .await
        .unwrap();
    assert!(
        !kept.contains("phone"),
        "a number that cannot be read stays as typed"
    );
}

#[tokio::test]
async fn phones_are_found_however_they_were_typed() {
    let (_database, mut environment) = database("phone_search").await;
    let peru = country(&mut environment, "base.pe").await;
    let partners = environment
        .create(
            "res.partner",
            vec![
                FieldValues::new()
                    .with("name", "Ana")
                    .with("phone", "987 654 321")
                    .with("country_id", peru),
                FieldValues::new()
                    .with("name", "Bea")
                    .with("phone", "(01) 411-1111"),
                FieldValues::new().with("name", "Carl"),
            ],
        )
        .await
        .unwrap();
    let ids = partners.ids().to_vec();
    for (term, expected) in [
        ("987654321", vec![ids[0]]),
        ("+51 987-654", vec![ids[0]]),
        ("0051987654321", vec![ids[0]]),
        ("411-1111", vec![ids[1]]),
    ] {
        let found = environment
            .search(
                "res.partner",
                &Domain::condition(
                    "phone_mobile_search",
                    DomainOperator::InsensitiveLike,
                    json!(term),
                ),
                &SearchOptions::new().order("id"),
            )
            .await
            .unwrap();
        assert_eq!(found.ids(), expected.as_slice(), "searching {term}");
    }
    let without = environment
        .search(
            "res.partner",
            &Domain::condition("phone_mobile_search", DomainOperator::Equal, json!(false))
                .and(Domain::condition("id", DomainOperator::In, json!(ids))),
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    assert_eq!(without.ids(), &[ids[2]]);
    let error = environment
        .search(
            "res.partner",
            &Domain::condition(
                "phone_mobile_search",
                DomainOperator::InsensitiveLike,
                json!("98"),
            ),
            &SearchOptions::new(),
        )
        .await
        .unwrap_err();
    assert!(error.to_string().contains("at least 3 characters"));
}
