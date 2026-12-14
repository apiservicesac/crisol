use chrono::Utc;
use crisol_core::{DomainParser, FieldValues, Value};
use crisol_hooks::{ModuleRoute, RouteRequest, RouteResponse};
use crisol_module_auth_signup::AuthSignupModule;
use crisol_module_auth_signup::routes::{PasswordResetRoute, SignupInfoRoute};
use crisol_module_base::BaseModule;
use crisol_module_bus::BusModule;
use crisol_module_mail::MailModule;
use crisol_orm::{Environment, SearchOptions};
use crisol_security::Authenticator;
use crisol_testkit::{SmtpCatcher, TestDatabase};
use crisol_transport::EgressPolicy;
use serde_json::json;

async fn database(label: &str, catcher: &SmtpCatcher) -> (TestDatabase, Environment) {
    let database = TestDatabase::with_modules(
        label,
        &[&BaseModule, &BusModule, &MailModule, &AuthSignupModule],
    )
    .await;
    let mut environment = database.company_environment().await;
    environment
        .create(
            "ir.mail_server",
            vec![
                FieldValues::new()
                    .with("name", "Catcher")
                    .with("smtp_host", SmtpCatcher::HOST)
                    .with("smtp_port", i64::from(catcher.port))
                    .with("smtp_encryption", "none"),
            ],
        )
        .await
        .unwrap();
    environment
        .create(
            "ir.config_parameter",
            vec![
                FieldValues::new()
                    .with("key", "web.base.url")
                    .with("value", "https://erp.example.com"),
            ],
        )
        .await
        .unwrap();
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
            FieldValues::new().with("email", "info@company.example"),
        )
        .await
        .unwrap();
    (database, environment)
}

fn token_of(message: &str) -> String {
    let unfolded = message.replace("=\r\n", "").replace("=3D", "=");
    let start = unfolded.find("token=").expect("a signup link") + "token=".len();
    unfolded[start..]
        .chars()
        .take_while(char::is_ascii_hexdigit)
        .collect()
}

#[tokio::test]
async fn invited_users_set_their_password_with_the_link_once() {
    let catcher = SmtpCatcher::start().await;
    EgressPolicy::allow_private_networks();
    let (_database, mut environment) = database("auth_signup_invite", &catcher).await;
    let created = environment
        .browse("res.users", Vec::new())
        .call(
            &mut environment,
            "web_create_users",
            json!({"emails": ["ana@example.com"]}),
        )
        .await
        .unwrap();
    let user_id = created[0].as_i64().unwrap();
    let messages = catcher.messages();
    assert_eq!(messages.len(), 1, "the invitation is sent at once");
    assert!(
        messages[0].contains("To: ana@example.com"),
        "{}",
        messages[0]
    );
    assert!(
        messages[0].contains("invites you to connect to Crisol"),
        "{}",
        messages[0]
    );
    assert!(messages[0].contains("https://erp.example.com/reset-password?token="));
    let token = token_of(&messages[0]);
    assert_eq!(token.len(), 64);

    let state = environment
        .browse("res.users", vec![user_id])
        .read(&mut environment, &["state"])
        .await
        .unwrap()[0]
        .get("state")
        .cloned();
    assert_eq!(state, Some(Value::from("new")));
    let info = environment
        .browse("res.users", Vec::new())
        .call(
            &mut environment,
            "signup_retrieve_info",
            json!({"token": token}),
        )
        .await
        .unwrap();
    assert_eq!(info["login"], "ana@example.com");
    let login = environment
        .browse("res.users", Vec::new())
        .call(
            &mut environment,
            "signup",
            json!({"token": token, "password": "a long secret"}),
        )
        .await
        .unwrap();
    assert_eq!(login, "ana@example.com");
    Authenticator::verify_password(&mut environment, user_id, "a long secret")
        .await
        .unwrap();
    let spent = environment
        .browse("res.users", Vec::new())
        .call(
            &mut environment,
            "signup_retrieve_info",
            json!({"token": token}),
        )
        .await
        .unwrap();
    assert_eq!(spent, json!(false), "a link works once");
    assert!(
        environment
            .browse("res.users", Vec::new())
            .call(
                &mut environment,
                "web_create_users",
                json!({"emails": [SmtpCatcher::REFUSED_RECIPIENT]}),
            )
            .await
            .is_err(),
        "an invitation the server refuses fails the invitation"
    );
    assert!(
        environment
            .browse("res.users", Vec::new())
            .call(
                &mut environment,
                "signup",
                json!({"token": token, "password": "another secret"})
            )
            .await
            .is_err()
    );
}

#[tokio::test]
async fn users_who_logged_in_get_a_reset_link_that_expires() {
    let catcher = SmtpCatcher::start().await;
    EgressPolicy::allow_private_networks();
    let (_database, mut environment) = database("auth_signup_reset", &catcher).await;
    let user_id = environment
        .create(
            "res.users",
            vec![
                FieldValues::new()
                    .with("name", "Luis")
                    .with("login", "luis")
                    .with("email", "luis@example.com"),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    environment
        .browse("res.users", vec![user_id])
        .write(
            &mut environment,
            FieldValues::new().with("login_date", Value::DateTime(Utc::now())),
        )
        .await
        .unwrap();
    environment
        .browse("res.users", Vec::new())
        .call(
            &mut environment,
            "reset_password",
            json!({"login": "LUIS@example.com"}),
        )
        .await
        .unwrap();
    environment
        .browse("res.users", Vec::new())
        .call(
            &mut environment,
            "reset_password",
            json!({"login": "nobody"}),
        )
        .await
        .unwrap();
    environment
        .create(
            "res.users",
            vec![
                FieldValues::new()
                    .with("name", "Mute")
                    .with("login", "mute"),
            ],
        )
        .await
        .unwrap();
    environment
        .browse("res.users", Vec::new())
        .call(&mut environment, "reset_password", json!({"login": "mute"}))
        .await
        .expect("a user without email answers like an unknown login");
    let messages = catcher.messages();
    assert_eq!(messages.len(), 1, "unknown logins send nothing");
    assert!(
        messages[0].contains("Subject: Password reset"),
        "{}",
        messages[0]
    );
    let token = token_of(&messages[0]);
    let partner = environment
        .search(
            "res.partner",
            &DomainParser::parse(&json!([["signup_type", "=", "reset"]])).unwrap(),
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    partner
        .write(
            &mut environment,
            FieldValues::new().with("signup_expiration", Value::DateTime(Utc::now())),
        )
        .await
        .unwrap();
    let expired = environment
        .browse("res.users", Vec::new())
        .call(
            &mut environment,
            "signup_retrieve_info",
            json!({"token": token}),
        )
        .await
        .unwrap();
    assert_eq!(expired, json!(false));
}

#[tokio::test]
async fn the_signup_routes_answer_a_bad_link_with_not_found_and_limit_resets() {
    let catcher = SmtpCatcher::start().await;
    let (_database, mut environment) = database("signup_routes", &catcher).await;
    let request = RouteRequest {
        query: [("token".to_owned(), "nonsense".to_owned())].into(),
        ..RouteRequest::default()
    };
    let answer = SignupInfoRoute
        .handle(&mut environment, &request)
        .await
        .unwrap();
    assert_eq!(
        answer,
        RouteResponse::NotFound(SignupInfoRoute::INVALID.to_owned())
    );
    assert!(PasswordResetRoute.runs_after_answer());
    assert_eq!(
        PasswordResetRoute.attempt_limits(),
        [PasswordResetRoute::BY_ADDRESS, PasswordResetRoute::BY_LOGIN]
    );
}
