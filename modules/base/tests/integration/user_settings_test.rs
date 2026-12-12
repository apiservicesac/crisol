use crisol_core::{Domain, ExternalIdentifier, FieldValues, Value};
use crisol_module_base::BaseModule;
use crisol_module_base::migrations::CreateUserSettings;
use crisol_orm::{Environment, ModuleMigration, SearchOptions};
use crisol_testkit::TestDatabase;
use serde_json::json;

async fn create_user(environment: &mut Environment, login: &str) -> i64 {
    environment
        .create(
            "res.users",
            vec![
                FieldValues::new()
                    .with("name", login)
                    .with("login", login)
                    .with("company_id", 1),
            ],
        )
        .await
        .unwrap()
        .ids()[0]
}

async fn settings_of(environment: &mut Environment, user_id: i64) -> Option<i64> {
    environment
        .browse("res.users", vec![user_id])
        .read(environment, &["res_users_settings_id"])
        .await
        .unwrap()
        .remove(0)
        .get("res_users_settings_id")
        .and_then(Value::as_integer)
}

#[tokio::test]
async fn every_user_gets_their_settings() {
    let database = TestDatabase::with_modules("base_user_settings", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let admin = environment
        .reference(&ExternalIdentifier::from_static("base.user_admin"))
        .await
        .unwrap();
    assert!(settings_of(&mut environment, admin).await.is_some());

    let user_id = create_user(&mut environment, "ana").await;
    let settings_id = settings_of(&mut environment, user_id).await.unwrap();
    let owners = environment
        .browse("res.users.settings", vec![settings_id])
        .read(&mut environment, &["user_id"])
        .await
        .unwrap();
    assert_eq!(
        owners[0].get("user_id").and_then(Value::as_integer),
        Some(user_id)
    );
}

#[tokio::test]
async fn the_migration_gives_settings_to_the_users_without_them() {
    let database = TestDatabase::with_modules("base_user_settings_migration", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let user_id = create_user(&mut environment, "luis").await;
    let user = environment.browse("res.users", vec![user_id]);
    user.write(&mut environment, FieldValues::new().with("active", false))
        .await
        .unwrap();
    let settings = environment
        .search(
            "res.users.settings",
            &Domain::equal("user_id", json!(user_id)),
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    settings.unlink(&mut environment).await.unwrap();
    assert_eq!(settings_of(&mut environment, user_id).await, None);

    CreateUserSettings.post(&mut environment).await.unwrap();
    assert!(settings_of(&mut environment, user_id).await.is_some());
    let count = environment
        .search_count(
            "res.users.settings",
            &Domain::equal("user_id", json!(user_id)),
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    assert_eq!(count, 1);
}
