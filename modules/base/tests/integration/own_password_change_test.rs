use crisol_core::FieldValues;
use crisol_module_base::BaseModule;
use crisol_testkit::TestDatabase;
use serde_json::json;

#[tokio::test]
async fn change_password_refuses_a_confirmation_that_differs() {
    let database = TestDatabase::with_modules("base_own_password_change", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let wizard = environment
        .create("change.password.own", vec![FieldValues::new()])
        .await
        .unwrap();
    let mismatch = wizard
        .call(
            &mut environment,
            "change_password",
            json!({ "new_password": "secret-1", "confirm_password": "secret-2" }),
        )
        .await
        .unwrap_err();
    assert!(
        mismatch
            .to_string()
            .contains("The new password and its confirmation must be identical."),
        "{mismatch}"
    );
    let empty = wizard
        .call(&mut environment, "change_password", json!({}))
        .await
        .unwrap_err();
    assert!(empty.to_string().contains("empty passwords"), "{empty}");
}
