use crisol_core::{FieldValues, Value};
use crisol_module_base::BaseModule;
use crisol_module_web::WebModule;
use crisol_orm::Environment;
use crisol_security::{PermissionEngine, UserContextLoader};
use crisol_testkit::TestDatabase;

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

async fn as_user(database: &TestDatabase, user_id: i64) -> Environment {
    let mut environment = database.environment().await;
    let user = UserContextLoader::load(&mut environment, user_id)
        .await
        .unwrap();
    let policy = PermissionEngine::new()
        .policy(&mut environment, &user)
        .await
        .unwrap();
    environment
        .with_context(|context| {
            context
                .with_user(user_id)
                .with_companies(user.company_ids.clone())
                .with_company(user.company_id)
        })
        .with_access_policy(policy)
}

async fn color_scheme(environment: &mut Environment, user_id: i64) -> Option<String> {
    environment
        .browse("res.users", vec![user_id])
        .read(environment, &["color_scheme"])
        .await
        .unwrap()
        .remove(0)
        .get("color_scheme")
        .and_then(Value::as_text)
        .map(str::to_owned)
}

#[tokio::test]
async fn users_follow_the_system_until_they_pick_a_theme() {
    let database = TestDatabase::with_modules("web_color_scheme", &[&BaseModule, &WebModule]).await;
    let mut environment = database.environment().await;
    let user_id = create_user(&mut environment, "ana").await;
    environment.commit().await.unwrap();

    let mut as_ana = as_user(&database, user_id).await;
    assert_eq!(
        color_scheme(&mut as_ana, user_id).await.as_deref(),
        Some("system")
    );
    as_ana
        .browse("res.users", vec![user_id])
        .write(&mut as_ana, FieldValues::new().with("color_scheme", "dark"))
        .await
        .unwrap();
    assert_eq!(
        color_scheme(&mut as_ana, user_id).await.as_deref(),
        Some("dark")
    );
}

#[tokio::test]
async fn administrators_set_the_theme_of_other_users() {
    let database =
        TestDatabase::with_modules("web_color_scheme_admin", &[&BaseModule, &WebModule]).await;
    let mut environment = database.environment().await;
    let user_id = create_user(&mut environment, "luis").await;
    environment.commit().await.unwrap();
    let admin = database
        .environment()
        .await
        .reference("base.user_admin")
        .await
        .unwrap();

    let mut as_admin = as_user(&database, admin).await;
    as_admin
        .browse("res.users", vec![user_id])
        .write(
            &mut as_admin,
            FieldValues::new().with("color_scheme", "light"),
        )
        .await
        .unwrap();
    assert_eq!(
        color_scheme(&mut as_admin, user_id).await.as_deref(),
        Some("light")
    );
    assert_eq!(
        color_scheme(&mut as_admin, admin).await.as_deref(),
        Some("system")
    );
}
