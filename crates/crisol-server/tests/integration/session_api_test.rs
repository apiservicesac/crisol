use std::net::SocketAddr;

use crate::support::TestServer;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode, header};
use crisol_core::Domain;
use crisol_module_base::services::ApiKeyIssuer;
use crisol_orm::SearchOptions;
use crisol_security::AttemptKind;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

#[tokio::test]
async fn login_session_and_logout() {
    let server = TestServer::start("api_session").await;
    let (status, body, _) = server
        .call("GET", "/api/v1/session", None, json!(null))
        .await;
    assert_eq!(
        (status, body["error"]["code"].as_str()),
        (StatusCode::UNAUTHORIZED, Some("not_authenticated"))
    );
    let (status, _, _) = server
        .call(
            "POST",
            "/api/v1/session/login",
            None,
            json!({ "login": "admin", "password": "wrong-password" }),
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let cookie = server.login("admin", "admin-password").await;
    let (status, body, _) = server
        .call("GET", "/api/v1/session", Some(&cookie), json!(null))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["user"]["login"], "admin");
    assert_eq!(
        body["lang_parameters"]["date_format"], "%d/%m/%Y",
        "dates follow the user's language"
    );
    assert!(
        body["groups"]
            .as_array()
            .unwrap()
            .contains(&json!("base.group_system"))
    );
    assert!(
        body["modules"].as_array().unwrap().contains(&json!("base")),
        "the client registers the addons of the installed modules"
    );

    let (status, _, _) = server
        .call("POST", "/api/v1/session/logout", Some(&cookie), json!({}))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _, _) = server
        .call("GET", "/api/v1/session", Some(&cookie), json!(null))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn api_keys_authenticate_as_bearer_tokens() {
    let server = TestServer::start("api_bearer").await;
    let cookie = server.login("admin", "admin-password").await;
    let (status, _, _) = server
        .call(
            "POST",
            "/api/v1/models/res.users.apikeys/call/generate",
            Some(&cookie),
            json!({ "ids": [], "arguments": { "name": "Integration" } }),
        )
        .await;
    assert_eq!(
        status,
        StatusCode::NOT_FOUND,
        "keys are only made through the identity check"
    );
    let admin = server.reference("base.user_admin").await;
    let mut environment = server.database.environment().await;
    let key = ApiKeyIssuer::issue(&mut environment, admin, "Integration", None, None)
        .await
        .unwrap();
    environment.commit().await.unwrap();
    let session = |authorization: String| {
        Request::builder()
            .method("GET")
            .uri("/api/v1/session")
            .header(header::AUTHORIZATION, authorization)
            .body(Body::empty())
            .unwrap()
    };
    let response = server
        .router
        .clone()
        .oneshot(session(format!("Bearer {key}")))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body["user"]["login"], "admin");
    let refused = server
        .router
        .clone()
        .oneshot(session("Bearer not-a-key".to_owned()))
        .await
        .unwrap();
    assert_eq!(refused.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn my_preferences_change_the_password_and_log_out_the_other_devices() {
    let server = TestServer::start("api_preferences_security").await;
    let cookie = server.login("admin", "admin-password").await;
    let other_device = server.login("admin", "admin-password").await;
    let (_, session, _) = server
        .call("GET", "/api/v1/session", Some(&cookie), json!(null))
        .await;
    let admin = session["user"]["id"].as_i64().unwrap();
    let models = "/api/v1/models";
    let (status, asked, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/call/preference_change_password"),
            Some(&cookie),
            json!({ "ids": [admin], "arguments": {} }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(asked["result"]["res_model"], "res.users.identitycheck");
    let (status, wrong, _) = server
        .call(
            "POST",
            &format!("{models}/res.users.identitycheck/call/run_check"),
            Some(&cookie),
            json!({ "ids": [asked["result"]["res_id"]], "arguments": { "password": "wrong" } }),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{wrong}");
    let (_, dialog, _) = server
        .call(
            "POST",
            &format!("{models}/res.users.identitycheck/call/run_check"),
            Some(&cookie),
            json!({ "ids": [asked["result"]["res_id"]], "arguments": { "password": "admin-password" } }),
        )
        .await;
    assert_eq!(dialog["result"]["res_model"], "change.password.own");
    let (_, wizard, _) = server
        .call(
            "POST",
            &format!("{models}/change.password.own/create"),
            Some(&cookie),
            json!({ "values": {} }),
        )
        .await;
    let (status, changed, _) = server
        .call(
            "POST",
            &format!("{models}/change.password.own/call/change_password"),
            Some(&cookie),
            json!({
                "ids": [wizard["id"]],
                "arguments": { "new_password": "new-secret", "confirm_password": "new-secret" }
            }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(changed["result"]["tag"], "reload");
    let (status, _, _) = server
        .call(
            "POST",
            "/api/v1/session/login",
            None,
            json!({ "login": "admin", "password": "admin-password" }),
        )
        .await;
    assert_eq!(
        status,
        StatusCode::UNAUTHORIZED,
        "the old password no longer works"
    );
    let (status, _, _) = server
        .call("GET", "/api/v1/session", Some(&other_device), json!(null))
        .await;
    assert_eq!(
        status,
        StatusCode::UNAUTHORIZED,
        "changing the password logs the other devices out"
    );
    let newest_device = server.login("admin", "new-secret").await;

    let (status, logged_out, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/call/action_revoke_all_devices"),
            Some(&cookie),
            json!({ "ids": [admin], "arguments": {} }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        logged_out["result"]["tag"], "reload",
        "the identity was checked a moment ago"
    );
    for (device, expected) in [
        (&cookie, StatusCode::OK),
        (&other_device, StatusCode::UNAUTHORIZED),
        (&newest_device, StatusCode::UNAUTHORIZED),
    ] {
        let (status, _, _) = server
            .call("GET", "/api/v1/session", Some(device), json!(null))
            .await;
        assert_eq!(status, expected, "only this device stays logged in");
    }
}

#[tokio::test]
async fn administrators_logging_in_save_the_base_url_and_signup_needs_its_module() {
    let server = TestServer::start("server_base_url").await;
    let request = Request::builder()
        .method("POST")
        .uri("/api/v1/session/login")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::HOST, "erp.example.com")
        .header("x-forwarded-proto", "https")
        .extension(ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 40000))))
        .body(Body::from(
            json!({"login": "admin", "password": "admin-password"}).to_string(),
        ))
        .unwrap();
    let response = server.router.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let mut environment = server.database.environment().await;
    let rows = environment
        .search_read(
            "ir.config_parameter",
            &Domain::equal("key", json!("web.base.url")),
            &["value"],
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    assert_eq!(
        rows[0].get("value"),
        Some(&crisol_core::Value::from("https://erp.example.com"))
    );

    let (status, _, _) = server
        .call("GET", "/api/v1/auth/signup?token=abc", None, Value::Null)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "without auth_signup");
}

#[tokio::test]
async fn wrong_passwords_lock_the_login_for_a_while() {
    let server = TestServer::start("api_login_attempts").await;
    let wrong = json!({ "login": "admin", "password": "wrong-password" });
    for _ in 0..AttemptKind::FAILED_LOGIN_BY_LOGIN.limit {
        let (status, _, _) = server
            .call("POST", "/api/v1/session/login", None, wrong.clone())
            .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
    let (status, body, _) = server
        .call(
            "POST",
            "/api/v1/session/login",
            None,
            json!({ "login": "Admin ", "password": "admin-password" }),
        )
        .await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{body}");
    assert_eq!(body["error"]["code"], "too_many_requests");
}

#[tokio::test]
async fn requests_run_in_the_user_timezone() {
    let server = TestServer::start("api_timezone").await;
    let cookie = server.login("admin", "admin-password").await;
    let models = "/api/v1/models";
    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/write"),
            Some(&cookie),
            json!({ "ids": [1], "values": { "tz": "America/Lima" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (_, created, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/create"),
            Some(&cookie),
            json!({ "values": { "name": "Acme" } }),
        )
        .await;
    let (_, read, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/read"),
            Some(&cookie),
            json!({ "ids": [created["id"]], "fields": ["tz", "lang"] }),
        )
        .await;
    assert_eq!(read["records"][0]["tz"], "America/Lima");
    assert_eq!(read["records"][0]["lang"], "es_PE");
}

#[tokio::test]
async fn administrators_change_the_password_of_other_users() {
    let server = TestServer::start("api_change_password_wizard").await;
    let cookie = server.login("admin", "admin-password").await;
    let models = "/api/v1/models";
    let (_, company, _) = server
        .call(
            "POST",
            &format!("{models}/res.company/search_read"),
            Some(&cookie),
            json!({ "domain": [], "fields": ["id"], "limit": 1, "offset": 0 }),
        )
        .await;
    let company = company["records"][0]["id"].as_i64().unwrap();
    let (_, ana, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/create"),
            Some(&cookie),
            json!({ "values": { "name": "Ana Ruiz", "login": "ana", "company_id": company, "company_ids": [company] } }),
        )
        .await;
    let ana = ana["id"].as_i64().unwrap();
    let (_, wizard, _) = server
        .call(
            "POST",
            &format!("{models}/change.password.wizard/create"),
            Some(&cookie),
            json!({ "values": { "user_ids": [ana] } }),
        )
        .await;
    let call = json!({ "ids": [wizard["id"]], "arguments": { "new_passwords": { ana.to_string(): "ana-new-secret" } } });
    let (_, asked, _) = server
        .call(
            "POST",
            &format!("{models}/change.password.wizard/call/change_password_button"),
            Some(&cookie),
            call.clone(),
        )
        .await;
    assert_eq!(
        asked["result"]["res_model"], "res.users.identitycheck",
        "{asked}"
    );
    let (status, checked, _) = server
        .call(
            "POST",
            &format!("{models}/res.users.identitycheck/call/run_check"),
            Some(&cookie),
            json!({ "ids": [asked["result"]["res_id"]], "arguments": { "password": "admin-password" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{checked}");
    let (status, closed, _) = server
        .call(
            "POST",
            &format!("{models}/change.password.wizard/call/change_password_button"),
            Some(&cookie),
            call,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{closed}");
    assert_eq!(closed["result"]["type"], "ir.actions.act_window_close");
    let ana_session = server.login("ana", "ana-new-secret").await;
    assert!(!ana_session.is_empty());

    let (_, empty, _) = server
        .call(
            "POST",
            &format!("{models}/change.password.wizard/create"),
            Some(&cookie),
            json!({ "values": { "user_ids": [ana] } }),
        )
        .await;
    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/change.password.wizard/call/change_password_button"),
            Some(&cookie),
            json!({ "ids": [empty["id"]], "arguments": { "new_passwords": {} } }),
        )
        .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "a blank change is refused"
    );
}

#[tokio::test]
async fn users_work_in_the_companies_they_choose_among_their_own() {
    let server = TestServer::start("api_active_companies").await;
    let cookie = server.login("admin", "admin-password").await;
    let models = "/api/v1/models";
    let (_, main, _) = server
        .call(
            "POST",
            &format!("{models}/res.company/search_read"),
            Some(&cookie),
            json!({ "domain": [], "fields": ["id"], "limit": 1, "offset": 0 }),
        )
        .await;
    let main = main["records"][0]["id"].as_i64().unwrap();
    let (_, branch, _) = server
        .call(
            "POST",
            &format!("{models}/res.company/create"),
            Some(&cookie),
            json!({ "values": { "name": "Sucursal Arequipa", "parent_id": main } }),
        )
        .await;
    let branch = branch["id"].as_i64().unwrap();
    let admin = server.reference("base.user_admin").await;
    server
        .call(
            "POST",
            &format!("{models}/res.users/write"),
            Some(&cookie),
            json!({ "ids": [admin], "values": { "company_ids": [main, branch] } }),
        )
        .await;
    let (_, partner, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/create"),
            Some(&cookie),
            json!({ "values": { "name": "Cliente de Lima", "company_id": main } }),
        )
        .await;
    let partner = partner["id"].as_i64().unwrap();

    let (status, session) = server
        .client
        .call_with_headers(
            "GET",
            "/api/v1/session",
            &cookie,
            &[("x-crisol-companies", &format!("{branch},999999"))],
            json!(null),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{session}");
    assert_eq!(session["company"]["id"], json!(branch));
    assert_eq!(session["company"]["parent_id"], json!(main));
    assert_eq!(session["active_company_ids"], json!([branch]));
    assert_eq!(
        session["companies"].as_array().unwrap().len(),
        2,
        "{session}"
    );
    let (_, seen) = server
        .client
        .call_with_headers(
            "POST",
            &format!("{models}/res.partner/search_read"),
            &cookie,
            &[("x-crisol-companies", &branch.to_string())],
            json!({ "domain": [["id", "=", partner]], "fields": ["id"], "limit": 1, "offset": 0 }),
        )
        .await;
    assert_eq!(
        seen["records"],
        json!([]),
        "records of other companies are hidden"
    );

    let (_, session) = server
        .client
        .call_with_headers(
            "GET",
            "/api/v1/session",
            &cookie,
            &[("x-crisol-companies", "999999")],
            json!(null),
        )
        .await;
    assert_eq!(
        session["active_company_ids"],
        json!([main, branch]),
        "unknown companies are ignored"
    );
}

#[tokio::test]
async fn metadata_version_follows_what_the_client_keeps() {
    let server = TestServer::start("api_metadata_version").await;
    let cookie = server.login("admin", "admin-password").await;
    let version = async || {
        let (status, body, _) = server
            .call("GET", "/api/v1/session", Some(&cookie), json!(null))
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        body["metadata_version"].as_str().unwrap().to_owned()
    };
    let first = version().await;
    assert_eq!(first, version().await, "the version is stable");

    let (status, body, _) = server
        .call(
            "POST",
            "/api/v1/models/res.partner/create",
            Some(&cookie),
            json!({ "values": { "name": "Not metadata" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(first, version().await, "records keep the version");

    let (status, body, _) = server
        .call(
            "POST",
            "/api/v1/models/ir.filters/create",
            Some(&cookie),
            json!({ "values": { "name": "Companies", "model_id": "res.partner", "domain": "[]" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_ne!(first, version().await, "a new favorite changes the version");
}
