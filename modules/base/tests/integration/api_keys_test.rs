use chrono::{Duration, Utc};
use crisol_core::{Domain, DomainOperator, Value};
use crisol_orm::SearchOptions;
use crisol_security::{ApiKeyAuthenticator, UserContextLoader};
use crisol_testkit::TestDatabase;
use serde_json::json;

#[tokio::test]
async fn api_keys_are_shown_once_and_log_their_user_in() {
    let database = TestDatabase::with_base("base_api_keys").await;
    let mut environment = database.environment().await;
    let admin = environment
        .search(
            "res.users",
            &Domain::condition("login", DomainOperator::Equal, json!("admin")),
            &SearchOptions::new(),
        )
        .await
        .unwrap()
        .ids()[0];
    let key = ApiKeyAuthenticator::generate(&mut environment, admin, "Reports", None, None)
        .await
        .unwrap();
    let user = ApiKeyAuthenticator::resolve(&mut environment, &key)
        .await
        .unwrap();
    assert_eq!(user.user_id, admin);
    let stored = environment
        .search_read(
            "res.users.apikeys",
            &Domain::all(),
            &["name", "key", "index"],
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    assert_eq!(stored[0].get("name"), Some(&Value::from("Reports")));
    assert_ne!(
        stored[0].get("key"),
        Some(&Value::from(key.as_str())),
        "only the hash is stored"
    );
    assert!(
        ApiKeyAuthenticator::resolve(&mut environment, &format!("{key}x"))
            .await
            .is_err()
    );

    let expired = ApiKeyAuthenticator::generate(
        &mut environment,
        admin,
        "Old",
        None,
        Some(Utc::now() - Duration::minutes(1)),
    )
    .await
    .unwrap();
    assert!(
        ApiKeyAuthenticator::resolve(&mut environment, &expired)
            .await
            .is_err()
    );
    let scoped = ApiKeyAuthenticator::generate(&mut environment, admin, "Mail", Some("mail"), None)
        .await
        .unwrap();
    assert!(
        ApiKeyAuthenticator::resolve(&mut environment, &scoped)
            .await
            .is_err(),
        "a key scoped to something else does not open the API"
    );

    let mut as_admin = database
        .environment()
        .await
        .with_user(admin)
        .with_companies(
            UserContextLoader::load(&mut environment, admin)
                .await
                .unwrap()
                .company_ids,
        );
    let generated = as_admin
        .browse("res.users.apikeys", Vec::new())
        .call(&mut as_admin, "generate", json!({ "name": "Script" }))
        .await
        .unwrap();
    assert_eq!(generated["key"].as_str().map(str::len), Some(64));
    let invalid = as_admin
        .browse("res.users.apikeys", Vec::new())
        .call(&mut as_admin, "generate", json!({ "name": " " }))
        .await;
    assert!(invalid.is_err(), "a key needs a description");
}

#[tokio::test]
async fn new_api_keys_ask_for_the_password_then_show_the_key_once() {
    let database = TestDatabase::with_base("base_api_key_wizard").await;
    let mut environment = database.environment().await;
    let admin = environment
        .search(
            "res.users",
            &Domain::condition("login", DomainOperator::Equal, json!("admin")),
            &SearchOptions::new(),
        )
        .await
        .unwrap()
        .ids()[0];
    crisol_security::Authenticator::set_password(&mut environment, "admin", "secret-password")
        .await
        .unwrap();
    let (_, context) =
        crisol_security::Authenticator::login(&mut environment, "admin", "secret-password")
            .await
            .unwrap();
    let mut without_session = database.environment().await.with_user(admin);
    assert!(
        without_session
            .browse("res.users", vec![admin])
            .call(&mut without_session, "api_key_wizard", json!({}))
            .await
            .is_err(),
        "only in an interactive session"
    );
    without_session.rollback().await.unwrap();

    let mut environment = environment
        .with_user(admin)
        .with_session(context.session_id.expect("a session"));
    let check = environment
        .browse("res.users", vec![admin])
        .call(&mut environment, "api_key_wizard", json!({}))
        .await
        .unwrap();
    assert_eq!(check["res_model"], "res.users.identitycheck");
    let check_id = check["res_id"].as_i64().unwrap();
    assert!(
        environment
            .browse("res.users.identitycheck", vec![check_id])
            .call(
                &mut environment,
                "run_check",
                json!({ "password": "wrong" })
            )
            .await
            .is_err()
    );
    let wizard = environment
        .browse("res.users.identitycheck", vec![check_id])
        .call(
            &mut environment,
            "run_check",
            json!({ "password": "secret-password" }),
        )
        .await
        .unwrap();
    assert_eq!(wizard["res_model"], "res.users.apikeys.description");
    assert_eq!(wizard["target"], "new");

    let mut resolver = crisol_orm::SelectionResolver::new();
    let durations: Vec<String> = resolver
        .options(
            &mut environment,
            "res.users.apikeys.description",
            "duration",
        )
        .await
        .unwrap()
        .into_iter()
        .map(|option| option.value)
        .collect();
    assert_eq!(
        durations,
        ["1", "7", "30", "90", "180", "365", "0", "-1"],
        "administrators may also keep a key forever or pick a date"
    );
    let descriptions = environment
        .create(
            "res.users.apikeys.description",
            vec![
                crisol_core::FieldValues::new()
                    .with("name", "Reports")
                    .with("duration", "7"),
            ],
        )
        .await
        .unwrap();
    let rows = descriptions
        .read(&mut environment, &["expiration_date"])
        .await
        .unwrap();
    let Some(Value::DateTime(expiration)) = rows[0].get("expiration_date").cloned() else {
        panic!("a week from today")
    };
    assert!(expiration > Utc::now() + Duration::days(6));
    let shown = descriptions
        .call(&mut environment, "make_key", json!({}))
        .await
        .unwrap();
    assert_eq!(shown["res_model"], "res.users.apikeys.show");
    let key = shown["context"]["default_key"].as_str().unwrap().to_owned();
    assert_eq!(
        ApiKeyAuthenticator::resolve(&mut environment, &key)
            .await
            .unwrap()
            .user_id,
        admin
    );
    assert_eq!(
        environment
            .search_count("res.users.apikeys.description", &Domain::all())
            .await
            .unwrap(),
        0,
        "the description goes once the key exists"
    );

    let keys = environment
        .search("res.users.apikeys", &Domain::all(), &SearchOptions::new())
        .await
        .unwrap();
    keys.call(&mut environment, "remove", json!({}))
        .await
        .unwrap();
    assert!(
        ApiKeyAuthenticator::resolve(&mut environment, &key)
            .await
            .is_err(),
        "removed within the identity check's ten minutes"
    );
}
