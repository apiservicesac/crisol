use crisol_core::{ExternalIdentifier, FieldValues, Value};
use crisol_module_base::BaseModule;
use crisol_module_bus::BusModule;
use crisol_module_mail::MailModule;
use crisol_module_phone_validation::PhoneValidationModule;
use crisol_testkit::TestDatabase;
use serde_json::json;

#[tokio::test]
async fn blacklisted_numbers_mark_contacts_until_removed_with_a_reason() {
    let database = TestDatabase::with_modules(
        "phone_blacklist",
        &[&BaseModule, &BusModule, &MailModule, &PhoneValidationModule],
    )
    .await;
    let mut environment = database.company_environment().await;
    let peru = environment
        .reference(&ExternalIdentifier::parse("base.pe").unwrap())
        .await
        .unwrap();
    let partner = environment
        .create(
            "res.partner",
            vec![
                FieldValues::new()
                    .with("name", "Ana Ruiz")
                    .with("phone", "987 654 321")
                    .with("country_id", peru),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let blacklisted = async |environment: &mut crisol_orm::Environment| {
        environment
            .browse("res.partner", vec![partner])
            .read(environment, &["phone_sanitized_blacklisted"])
            .await
            .unwrap()[0]
            .get("phone_sanitized_blacklisted")
            .cloned()
    };
    assert_eq!(
        blacklisted(&mut environment).await,
        Some(Value::Boolean(false))
    );

    let entry = environment
        .create(
            "phone.blacklist",
            vec![FieldValues::new().with("number", "+51 987-654-321")],
        )
        .await
        .unwrap();
    let stored = entry.read(&mut environment, &["number"]).await.unwrap();
    assert_eq!(stored[0].get("number"), Some(&Value::from("+51987654321")));
    assert_eq!(
        blacklisted(&mut environment).await,
        Some(Value::Boolean(true))
    );
    assert!(
        environment
            .create(
                "phone.blacklist",
                vec![FieldValues::new().with("number", "not a number")]
            )
            .await
            .is_err()
    );

    let action = environment
        .browse("res.partner", vec![partner])
        .call(&mut environment, "phone_action_blacklist_remove", json!({}))
        .await
        .unwrap();
    assert_eq!(action["context"]["default_phone"], json!("+51987654321"));
    let wizard = environment
        .create(
            "phone.blacklist.remove",
            vec![
                FieldValues::new()
                    .with("phone", "+51987654321")
                    .with("reason", "Volvió a suscribirse"),
            ],
        )
        .await
        .unwrap();
    wizard
        .call(&mut environment, "action_unblacklist_apply", json!({}))
        .await
        .unwrap();
    assert_eq!(
        blacklisted(&mut environment).await,
        Some(Value::Boolean(false))
    );
}
