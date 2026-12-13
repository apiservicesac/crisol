use crisol_core::{Domain, FieldValues, Value};
use crisol_module_base::BaseModule;
use crisol_module_base::services::DeviceTracker;
use crisol_orm::SearchOptions;
use crisol_security::{Authenticator, ClientDescription, SessionLoader};
use crisol_testkit::TestDatabase;
use serde_json::json;

#[tokio::test]
async fn users_are_contacts_and_their_logins_are_logged() {
    let database = TestDatabase::with_modules("base_users", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let spanish = Domain::equal("code", json!("es_PE"));
    environment
        .search(
            "res.lang",
            &spanish,
            &SearchOptions::new().include_archived(),
        )
        .await
        .unwrap()
        .write(&mut environment, FieldValues::new().with("active", true))
        .await
        .unwrap();
    let company = environment
        .search(
            "res.company",
            &Domain::all(),
            &SearchOptions::new().limit(1),
        )
        .await
        .unwrap()
        .ids()[0];
    let users = environment
        .create(
            "res.users",
            vec![
                FieldValues::new()
                    .with("name", "Ana Ruiz")
                    .with("login", "ana")
                    .with("email", "ana@example.com")
                    .with("lang", "es_PE")
                    .with("tz", "America/Lima")
                    .with("company_id", company),
            ],
        )
        .await
        .unwrap();
    let user = &users
        .read(&mut environment, &["partner_id", "name", "lang"])
        .await
        .unwrap()[0];
    let partner_id = user.get("partner_id").and_then(Value::as_integer).unwrap();
    let partner = &environment
        .browse("res.partner", vec![partner_id])
        .read(
            &mut environment,
            &["name", "email", "lang", "tz", "user_ids"],
        )
        .await
        .unwrap()[0];
    assert_eq!(partner.get("name"), Some(&Value::from("Ana Ruiz")));
    assert_eq!(partner.get("email"), Some(&Value::from("ana@example.com")));
    assert_eq!(partner.get("lang"), Some(&Value::from("es_PE")));
    assert_eq!(partner.get("tz"), Some(&Value::from("America/Lima")));
    assert_eq!(
        partner.get("user_ids"),
        Some(&Value::Ids(users.ids().to_vec()))
    );

    users
        .write(&mut environment, FieldValues::new().with("lang", "en_US"))
        .await
        .unwrap();
    let partner = &environment
        .browse("res.partner", vec![partner_id])
        .read(&mut environment, &["lang"])
        .await
        .unwrap()[0];
    assert_eq!(
        partner.get("lang"),
        Some(&Value::from("en_US")),
        "preferences are written on the contact"
    );

    Authenticator::set_password(&mut environment, "ana", "secret-password")
        .await
        .unwrap();
    let ana = Authenticator::verify_credentials(&mut environment, "ana", "secret-password")
        .await
        .unwrap();
    Authenticator::open_session(&mut environment, ana)
        .await
        .unwrap();
    let logs = environment
        .search_read(
            "res.users.log",
            &Domain::equal("create_uid", json!(users.ids()[0])),
            &["create_date"],
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    assert_eq!(logs.len(), 1, "one log entry per login");
    let user = &users.read(&mut environment, &["login_date"]).await.unwrap()[0];
    assert_eq!(user.get("login_date"), logs[0].get("create_date"));
}

#[tokio::test]
async fn devices_follow_sessions_and_revoking_logs_them_out() {
    let database = TestDatabase::with_modules("base_devices", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    Authenticator::set_password(&mut environment, "admin", "admin-password")
        .await
        .unwrap();
    let admin = Authenticator::verify_credentials(&mut environment, "admin", "admin-password")
        .await
        .unwrap();
    let (token, user) = Authenticator::open_session(&mut environment, admin)
        .await
        .unwrap();
    let browser = ClientDescription::new(
        Some("203.0.113.7".to_owned()),
        "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0 Safari/537.36",
    );
    DeviceTracker::register(&mut environment, user.user_id, &token, &browser)
        .await
        .unwrap();
    DeviceTracker::touch(&mut environment, &token, &browser)
        .await
        .unwrap();
    let devices = environment
        .search_read(
            "res.device",
            &Domain::all(),
            &[
                "platform",
                "browser",
                "device_type",
                "ip_address",
                "user_id",
            ],
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    assert_eq!(devices.len(), 1);
    assert_eq!(devices[0].get("platform"), Some(&Value::from("linux")));
    assert_eq!(devices[0].get("browser"), Some(&Value::from("chrome")));
    assert_eq!(
        devices[0].get("device_type"),
        Some(&Value::from("computer"))
    );
    assert_eq!(
        environment
            .search_count("res.device.log", &Domain::all(), &SearchOptions::new())
            .await
            .unwrap(),
        1,
        "no entry within the hour"
    );
    let phone = ClientDescription::new(
        Some("198.51.100.4".to_owned()),
        "Mozilla/5.0 (Linux; Android 15) Chrome/140.0 Mobile Safari/537.36",
    );
    DeviceTracker::touch(&mut environment, &token, &phone)
        .await
        .unwrap();
    assert_eq!(
        environment
            .search_count("res.device.log", &Domain::all(), &SearchOptions::new())
            .await
            .unwrap(),
        2,
        "a new address is logged"
    );

    let device_id = devices[0].get("id").and_then(Value::as_integer).unwrap();
    environment
        .browse("res.device", vec![device_id])
        .call(&mut environment, "revoke", json!({}))
        .await
        .unwrap();
    assert!(
        SessionLoader::load(&mut environment, &token).await.is_err(),
        "the revoked session is logged out"
    );
    let revoked = environment
        .browse("res.device", vec![device_id])
        .read(&mut environment, &["revoked"])
        .await
        .unwrap();
    assert_eq!(revoked[0].get("revoked"), Some(&Value::Boolean(true)));
}

#[tokio::test]
async fn users_are_created_from_their_email_to_invite_them() {
    let database =
        crisol_testkit::TestDatabase::with_modules("base_users_invite", &[&BaseModule]).await;
    let mut environment = database.company_environment().await;
    let created = environment
        .browse("res.users", Vec::new())
        .call(
            &mut environment,
            "web_create_users",
            serde_json::json!({"emails": [" Ana@Example.com", "", "luis@example.com", "ana@example.com"]}),
        )
        .await
        .unwrap();
    let ids: Vec<i64> = serde_json::from_value(created).unwrap();
    assert_eq!(ids.len(), 2);
    let users = environment
        .browse("res.users", ids)
        .read(
            &mut environment,
            &["login", "email", "name", "company_id", "company_ids"],
        )
        .await
        .unwrap();
    assert_eq!(
        users[0].get("login"),
        Some(&crisol_core::Value::from("ana@example.com"))
    );
    assert_eq!(
        users[0].get("email"),
        Some(&crisol_core::Value::from("ana@example.com"))
    );
    assert_eq!(
        users[1].get("name"),
        Some(&crisol_core::Value::from("luis@example.com"))
    );
}
