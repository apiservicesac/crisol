use crisol_core::{DomainParser, FieldValues, Value};
use crisol_module_auth_totp::AuthTotpModule;
use crisol_module_auth_totp_mail::AuthTotpMailModule;
use crisol_module_auth_totp_mail::services::TotpMailLogin;
use crisol_module_base::BaseModule;
use crisol_module_base::services::{ConfigParameters, XmlReferences};
use crisol_module_mail::MailModule;
use crisol_orm::{Environment, SearchOptions};
use crisol_testkit::{SmtpCatcher, TestDatabase};
use crisol_transport::EgressPolicy;
use serde_json::{Value as Json, json};

/// `auth_totp_mail` installed, mail going to a local catcher, and Ann, an
/// internal user with an email.
async fn database(label: &str, catcher: &SmtpCatcher) -> (TestDatabase, Environment, i64) {
    let database = TestDatabase::installed_from_template(
        "auth_totp_mail",
        label,
        &[
            &BaseModule,
            &MailModule,
            &AuthTotpModule,
            &AuthTotpMailModule,
        ],
        &["auth_totp_mail"],
    )
    .await;
    let mut environment = database
        .environment()
        .await
        .with_companies(vec![1])
        .with_company(1);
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
    ConfigParameters::set_str(
        &mut environment,
        "mail.default.from",
        Some("erp@example.com"),
    )
    .await
    .unwrap();
    let internal = XmlReferences::record_id(&mut environment, "base.group_user")
        .await
        .unwrap();
    let ann = environment
        .create(
            "res.users",
            vec![
                FieldValues::new()
                    .with("name", "Ann")
                    .with("login", "ann")
                    .with("email", "ann@example.com")
                    .with("group_ids", Value::Ids(vec![internal])),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    (database, environment, ann)
}

async fn call(environment: &mut Environment, user: i64, method: &str, arguments: Json) -> Json {
    environment
        .browse("res.users", vec![user])
        .call(environment, method, arguments)
        .await
        .unwrap()
}

#[tokio::test]
async fn the_policy_asks_for_a_code_by_email_that_logs_in() {
    let catcher = SmtpCatcher::start().await;
    EgressPolicy::allow_private_networks();
    let (_database, mut environment, ann) = database("totp_mail_policy", &catcher).await;
    assert_eq!(
        call(&mut environment, ann, "mfa_type", json!({})).await,
        Json::Null
    );
    ConfigParameters::set_str(
        &mut environment,
        "auth_totp.policy",
        Some("employee_required"),
    )
    .await
    .unwrap();
    assert_eq!(
        call(&mut environment, ann, "mfa_type", json!({})).await,
        json!("totp_mail")
    );

    let sent = call(
        &mut environment,
        ann,
        "mfa_prepare",
        json!({"ip": "10.0.0.7", "browser": "firefox"}),
    )
    .await;
    assert_eq!(sent, json!({"ok": true}));
    let code = TotpMailLogin::code(&mut environment, ann).await.unwrap();
    let messages = catcher.messages();
    assert_eq!(messages.len(), 1);
    assert!(messages[0].contains(&code), "the email carries the code");
    assert!(messages[0].contains("10.0.0.7"));

    let wrong = call(
        &mut environment,
        ann,
        "mfa_check",
        json!({"code": "000000"}),
    )
    .await;
    assert!(wrong["error"].as_str().unwrap().contains("double-check"));
    let right = call(&mut environment, ann, "mfa_check", json!({"code": code})).await;
    assert_eq!(right, json!({"ok": true}));

    environment
        .browse("res.users", vec![ann])
        .write(
            &mut environment,
            FieldValues::new().with("totp_secret", "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ"),
        )
        .await
        .unwrap();
    assert_eq!(
        call(&mut environment, ann, "mfa_type", json!({})).await,
        json!("totp"),
        "an authenticator app wins over the email"
    );
}

#[tokio::test]
async fn emails_are_limited_to_five_an_hour() {
    let catcher = SmtpCatcher::start().await;
    EgressPolicy::allow_private_networks();
    let (_database, mut environment, ann) = database("totp_mail_limit", &catcher).await;
    ConfigParameters::set_str(&mut environment, "auth_totp.policy", Some("all_required"))
        .await
        .unwrap();
    for _ in 0..5 {
        assert_eq!(
            call(&mut environment, ann, "mfa_prepare", json!({})).await,
            json!({"ok": true})
        );
    }
    let blocked = call(&mut environment, ann, "mfa_prepare", json!({})).await;
    assert!(
        blocked["error"]
            .as_str()
            .unwrap()
            .contains("authentication mails")
    );
    assert_eq!(catcher.messages().len(), 5);
}

#[tokio::test]
async fn enabling_or_disabling_the_second_factor_tells_the_user() {
    let catcher = SmtpCatcher::start().await;
    EgressPolicy::allow_private_networks();
    let (_database, mut environment, ann) = database("totp_mail_alerts", &catcher).await;
    for secret in [Value::from("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ"), Value::Null] {
        environment
            .browse("res.users", vec![ann])
            .write(
                &mut environment,
                FieldValues::new().with("totp_secret", secret),
            )
            .await
            .unwrap();
    }
    let subjects: Vec<String> = environment
        .search_read(
            "mail.mail",
            &DomainParser::parse(&json!([])).unwrap(),
            &["subject"],
            &SearchOptions::new().order("id"),
        )
        .await
        .unwrap()
        .iter()
        .map(|mail| {
            mail.get("subject")
                .and_then(Value::as_text)
                .unwrap_or_default()
                .to_owned()
        })
        .collect();
    assert_eq!(
        subjects,
        vec![
            "Security Update: 2FA Activated",
            "Security Update: 2FA Deactivated"
        ]
    );
}

#[tokio::test]
async fn administrators_invite_users_to_use_two_factor_authentication() {
    let catcher = SmtpCatcher::start().await;
    EgressPolicy::allow_private_networks();
    let (_database, mut environment, ann) = database("totp_mail_invite", &catcher).await;
    ConfigParameters::set_str(
        &mut environment,
        "web.base.url",
        Some("https://erp.example.com"),
    )
    .await
    .unwrap();
    let answer = call(&mut environment, ann, "action_totp_invite", json!({})).await;
    assert!(
        answer["params"]["message"]
            .as_str()
            .unwrap()
            .contains("Ann")
    );
    let messages = catcher.messages();
    assert_eq!(messages.len(), 1);
    assert!(messages[0].contains("https://erp.example.com/crisol"));
}

#[tokio::test]
async fn the_setting_enforces_employees_first() {
    let catcher = SmtpCatcher::start().await;
    EgressPolicy::allow_private_networks();
    let (_database, mut environment, _ann) = database("totp_mail_settings", &catcher).await;
    let changed = environment
        .onchange(
            "res.config.settings",
            FieldValues::new().with("auth_totp_enforce", true),
            Some("auth_totp_enforce"),
        )
        .await
        .unwrap();
    assert_eq!(
        changed.get("auth_totp_policy"),
        Some(&Value::from("employee_required"))
    );
    ConfigParameters::set_str(&mut environment, "auth_totp.policy", Some("all_required"))
        .await
        .unwrap();
    let settings = environment
        .browse("res.config.settings", Vec::new())
        .call(&mut environment, "default_get", json!({}))
        .await
        .unwrap();
    assert_eq!(settings["auth_totp_enforce"], json!(true));
    assert_eq!(settings["auth_totp_policy"], json!("all_required"));
}
