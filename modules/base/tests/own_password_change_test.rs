mod support;

use crisol_core::FieldValues;
use serde_json::json;
use support::BaseDatabase;

#[tokio::test]
async fn change_password_refuses_a_confirmation_that_differs() {
    let database = BaseDatabase::create("base_own_password_change").await;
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
