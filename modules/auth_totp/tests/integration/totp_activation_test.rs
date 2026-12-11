use chrono::Utc;
use crisol_core::{FieldValues, Value};
use crisol_module_auth_totp::AuthTotpModule;
use crisol_module_auth_totp::routes::SecondFactorRoute;
use crisol_module_auth_totp::services::{Base32, Totp, TrustedDevices};
use crisol_module_base::BaseModule;
use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_orm::{Environment, ModuleRoute, RouteAccess, RouteRequest, RouteResponse};
use crisol_security::Authenticator;
use crisol_testkit::TestDatabase;
use serde_json::{Value as Json, json};

/// `auth_totp` installed and Ann, an internal user with a password, logged
/// in (her session's identity freshly checked).
async fn database(label: &str) -> (TestDatabase, i64, i64) {
    let database = TestDatabase::with_modules(label, &[&BaseModule, &AuthTotpModule]).await;
    let mut environment = database.company_environment().await;
    let internal = environment.reference("base.group_user").await.unwrap();
    let ann = environment
        .create(
            "res.users",
            vec![
                FieldValues::new()
                    .with("name", "Ann")
                    .with("login", "ann")
                    .with("group_ids", Value::Ids(vec![internal])),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    Authenticator::set_password(&mut environment, "ann", "ann-password")
        .await
        .unwrap();
    let signed_in = Authenticator::verify_credentials(&mut environment, "ann", "ann-password")
        .await
        .unwrap();
    let (_, context) = Authenticator::open_session(&mut environment, signed_in)
        .await
        .unwrap();
    let session = context.session_id.unwrap();
    environment
        .browse("auth.session", vec![session])
        .write(
            &mut environment,
            FieldValues::new().with("identity_checked_at", Value::DateTime(Utc::now())),
        )
        .await
        .unwrap();
    environment.commit().await.unwrap();
    (database, ann, session)
}

async fn as_user(database: &TestDatabase, user_id: i64, session: i64) -> Environment {
    database.environment().await.with_context(|context| {
        context
            .with_user(user_id)
            .with_companies(vec![1])
            .with_company(1)
            .with_session(session)
    })
}

fn current_code(secret: &str) -> String {
    let totp = Totp::new(Base32::decode(secret).unwrap());
    totp.code(u64::try_from(Utc::now().timestamp() / Totp::TIMESTEP).unwrap())
}

/// Enables Ann's second factor through the activation dialog; answers her secret.
async fn enable(environment: &mut Environment, ann: i64) -> String {
    let action = environment
        .browse("res.users", vec![ann])
        .call(environment, "action_totp_enable_wizard", json!({}))
        .await
        .unwrap();
    assert_eq!(action["res_model"], "auth_totp.wizard");
    let wizard = action["res_id"].as_i64().unwrap();
    let row = environment
        .browse("auth_totp.wizard", vec![wizard])
        .read(environment, &["secret", "url", "qrcode"])
        .await
        .unwrap()
        .remove(0);
    let secret = row
        .get("secret")
        .and_then(Value::as_text)
        .unwrap()
        .to_owned();
    assert!(
        row.get("url")
            .and_then(Value::as_text)
            .unwrap()
            .contains(":ann?secret=")
    );
    assert!(
        row.get("qrcode")
            .and_then(Value::as_text)
            .unwrap()
            .starts_with("data:image/svg+xml")
    );
    let wrong = environment
        .browse("auth_totp.wizard", vec![wizard])
        .call(environment, "enable", json!({"code": "12a"}))
        .await
        .unwrap_err();
    assert!(wrong.to_string().contains("only contain numbers"));
    let enabled = environment
        .browse("auth_totp.wizard", vec![wizard])
        .call(
            environment,
            "enable",
            json!({"code": current_code(&secret)}),
        )
        .await
        .unwrap();
    assert_eq!(enabled["params"]["type"], "success");
    secret
}

async fn call(environment: &mut Environment, user: i64, method: &str, arguments: Json) -> Json {
    environment
        .as_superuser(async |environment| {
            environment
                .browse("res.users", vec![user])
                .call(environment, method, arguments)
                .await
                .unwrap()
        })
        .await
}

#[tokio::test]
async fn a_user_enables_totp_and_the_login_asks_for_a_fresh_code() {
    let (database, ann, session) = database("totp_enable").await;
    let mut environment = as_user(&database, ann, session).await;
    assert_eq!(
        call(&mut environment, ann, "mfa_type", json!({})).await,
        Json::Null
    );
    let secret = enable(&mut environment, ann).await;
    let enabled = environment
        .browse("res.users", vec![ann])
        .read(&mut environment, &["totp_enabled"])
        .await
        .unwrap();
    assert_eq!(enabled[0].get("totp_enabled"), Some(&Value::Boolean(true)));
    assert_eq!(
        call(&mut environment, ann, "mfa_type", json!({})).await,
        json!("totp")
    );
    let again = environment
        .browse("res.users", vec![ann])
        .call(&mut environment, "action_totp_enable_wizard", json!({}))
        .await
        .unwrap_err();
    assert!(again.to_string().contains("already enabled"));

    let wrong = call(
        &mut environment,
        ann,
        "mfa_check",
        json!({"code": "000000"}),
    )
    .await;
    assert!(wrong["error"].as_str().unwrap().contains("double-check"));
    let spent = environment
        .browse("res.users", vec![ann])
        .read(&mut environment, &["totp_last_counter"])
        .await
        .unwrap()[0]
        .get("totp_last_counter")
        .and_then(Value::as_integer)
        .unwrap();
    let spent_code =
        Totp::new(Base32::decode(&secret).unwrap()).code(u64::try_from(spent).unwrap());
    let reused = call(
        &mut environment,
        ann,
        "mfa_check",
        json!({"code": spent_code}),
    )
    .await;
    assert!(
        reused["error"].as_str().unwrap().contains("latest"),
        "the code that enabled it is spent: {reused}"
    );
}

#[tokio::test]
async fn code_checks_are_limited_to_five_an_hour() {
    let (database, ann, session) = database("totp_rate_limit").await;
    let mut environment = as_user(&database, ann, session).await;
    enable(&mut environment, ann).await;
    for _ in 0..5 {
        let wrong = call(
            &mut environment,
            ann,
            "mfa_check",
            json!({"code": "000000", "ip": "10.0.0.1"}),
        )
        .await;
        assert!(wrong["error"].as_str().unwrap().contains("double-check"));
    }
    let blocked = call(
        &mut environment,
        ann,
        "mfa_check",
        json!({"code": "000000"}),
    )
    .await;
    assert!(
        blocked["error"]
            .as_str()
            .unwrap()
            .contains("reached the limit"),
        "{blocked}"
    );
}

#[tokio::test]
async fn trusted_browsers_skip_the_code_until_the_password_changes() {
    let (database, ann, session) = database("totp_trusted").await;
    let mut environment = as_user(&database, ann, session).await;
    let trusted = call(
        &mut environment,
        ann,
        "mfa_trust_device",
        json!({"name": "Firefox on Linux"}),
    )
    .await;
    let key = trusted["key"].as_str().unwrap().to_owned();
    assert_eq!(
        trusted["max_age"],
        json!(TrustedDevices::DEFAULT_AGE_DAYS * 24 * 3600)
    );
    assert_eq!(
        call(
            &mut environment,
            ann,
            "mfa_trusted_device",
            json!({"cookies": {"td_id": key}})
        )
        .await,
        json!(true)
    );
    assert_eq!(
        call(
            &mut environment,
            ann,
            "mfa_trusted_device",
            json!({"cookies": {"td_id": "forged"}})
        )
        .await,
        json!(false)
    );
    environment
        .as_superuser(async |environment| {
            Authenticator::set_password(environment, "ann", "new-password")
                .await
                .unwrap();
        })
        .await;
    assert_eq!(
        call(
            &mut environment,
            ann,
            "mfa_trusted_device",
            json!({"cookies": {"td_id": key}})
        )
        .await,
        json!(false)
    );
}

#[tokio::test]
async fn only_the_user_or_an_administrator_disables_it() {
    let (database, ann, session) = database("totp_disable").await;
    let mut environment = as_user(&database, ann, session).await;
    enable(&mut environment, ann).await;
    environment.commit().await.unwrap();

    let mut setup = database.company_environment().await;
    let internal = setup.reference("base.group_user").await.unwrap();
    let bob = setup
        .create(
            "res.users",
            vec![
                FieldValues::new()
                    .with("name", "Bob")
                    .with("login", "bob")
                    .with("group_ids", Value::Ids(vec![internal])),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    Authenticator::set_password(&mut setup, "bob", "bob-password")
        .await
        .unwrap();
    let bob_signed_in = Authenticator::verify_credentials(&mut setup, "bob", "bob-password")
        .await
        .unwrap();
    let (_, bob_context) = Authenticator::open_session(&mut setup, bob_signed_in)
        .await
        .unwrap();
    let bob_session = bob_context.session_id.unwrap();
    setup
        .browse("auth.session", vec![bob_session])
        .write(
            &mut setup,
            FieldValues::new().with("identity_checked_at", Value::DateTime(Utc::now())),
        )
        .await
        .unwrap();
    setup.commit().await.unwrap();

    let mut as_bob = as_user(&database, bob, bob_session).await;
    let refused = as_bob
        .browse("res.users", vec![ann])
        .call(&mut as_bob, "action_totp_disable", json!({}))
        .await
        .unwrap_err();
    assert!(refused.to_string().contains("Only administrators"));
    as_bob.rollback().await.unwrap();

    let mut environment = as_user(&database, ann, session).await;
    let disabled = environment
        .browse("res.users", vec![ann])
        .call(&mut environment, "action_totp_disable", json!({}))
        .await
        .unwrap();
    assert!(
        disabled["params"]["message"]
            .as_str()
            .unwrap()
            .contains("Ann")
    );
    assert_eq!(
        call(&mut environment, ann, "mfa_type", json!({})).await,
        Json::Null
    );
}

#[tokio::test]
async fn concurrent_code_checks_cannot_pass_the_limit() {
    let (database, ann, session) = database("totp_rate_limit_race").await;
    let mut environment = as_user(&database, ann, session).await;
    enable(&mut environment, ann).await;
    environment.commit().await.unwrap();
    let mut checks = tokio::task::JoinSet::new();
    for _ in 0..20 {
        let registry = database.registry.clone();
        let pool = database.pool.clone();
        checks.spawn(async move {
            let mut environment = Environment::begin(registry, &pool).await.unwrap();
            let answer = call(
                &mut environment,
                ann,
                "mfa_check",
                json!({"code": "000000"}),
            )
            .await;
            environment.commit().await.unwrap();
            answer
        });
    }
    let mut checked = 0;
    while let Some(answer) = checks.join_next().await {
        let answer = answer.unwrap();
        if !answer["error"]
            .as_str()
            .unwrap()
            .contains("reached the limit")
        {
            checked += 1;
        }
    }
    assert_eq!(
        checked, 5,
        "only five codes are checked, however many arrive at once"
    );
}

#[tokio::test]
async fn the_code_limit_lifts_after_an_hour() {
    let (database, ann, session) = database("totp_rate_limit_window").await;
    let mut environment = as_user(&database, ann, session).await;
    enable(&mut environment, ann).await;
    for _ in 0..5 {
        call(
            &mut environment,
            ann,
            "mfa_check",
            json!({"code": "000000"}),
        )
        .await;
    }
    let blocked = call(
        &mut environment,
        ann,
        "mfa_check",
        json!({"code": "000000"}),
    )
    .await;
    assert!(
        blocked["error"]
            .as_str()
            .unwrap()
            .contains("reached the limit")
    );
    environment
        .execute(SqlStatement::new(
            "UPDATE auth_totp_rate_limit_log SET create_date = create_date - interval '61 minutes'"
                .to_owned(),
            SqlParameters::new(),
        ))
        .await
        .unwrap();
    let again = call(
        &mut environment,
        ann,
        "mfa_check",
        json!({"code": "000000"}),
    )
    .await;
    assert!(
        again["error"].as_str().unwrap().contains("double-check"),
        "attempts older than an hour no longer count: {again}"
    );
}

#[tokio::test]
async fn the_second_factor_route_refuses_a_wrong_code_in_the_users_words() {
    let (database, ann, session) = database("totp_route").await;
    let mut environment = as_user(&database, ann, session).await;
    enable(&mut environment, ann).await;
    let request = RouteRequest {
        body: json!({"code": "000000", "remember": true}),
        user_id: Some(ann),
        ..RouteRequest::default()
    };
    assert_eq!(SecondFactorRoute.access(), RouteAccess::PendingSession);
    let answer = SecondFactorRoute
        .handle(&mut environment, &request)
        .await
        .unwrap();
    assert!(
        matches!(&answer, RouteResponse::Refused(reason) if reason.contains("double-check")),
        "{answer:?}"
    );
}
