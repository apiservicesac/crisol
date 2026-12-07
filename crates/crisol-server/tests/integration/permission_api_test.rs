use std::sync::Arc;

use crate::support::TestServer;
use axum::http::StatusCode;
use crisol_module_base::BaseModule;
use crisol_orm::{Environment, RegistryBuilder};
use crisol_security::Authenticator;
use serde_json::json;

#[tokio::test]
async fn internal_users_get_no_settings_and_no_writes_on_admin_models() {
    let server = TestServer::start("api_access").await;
    let admin = server.login("admin", "admin-password").await;
    let models = "/api/v1/models";
    let internal_user = server.reference("base.group_user").await;
    let partner_manager = server.reference("base.group_partner_manager").await;
    let (status, created, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/create"),
            Some(&admin),
            json!({ "values": { "name": "Ana", "login": "ana", "lang": "es_PE", "company_id": 1, "company_ids": [1], "group_ids": [internal_user, partner_manager] } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{created}");
    {
        let pool = &server.database.pool;
        let registry =
            Arc::new(RegistryBuilder::build(&[&BaseModule], &["base".to_owned()]).unwrap());
        let mut environment = Environment::begin(registry, pool).await.unwrap();
        Authenticator::set_password(&mut environment, "ana", "ana-password")
            .await
            .unwrap();
        environment.commit().await.unwrap();
    }
    let ana = server.login("ana", "ana-password").await;
    let (_, menus, _) = server
        .call("GET", "/api/v1/menus", Some(&ana), json!(null))
        .await;
    let names: Vec<&str> = menus
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|menu| menu["name"].as_str())
        .collect();
    assert_eq!(names, ["Contactos"]);
    let (status, body, _) = server
        .call(
            "POST",
            &format!("{models}/res.currency/create"),
            Some(&ana),
            json!({ "values": { "name": "BTC", "symbol": "B" } }),
        )
        .await;
    assert_eq!(
        (status, body["error"]["code"].as_str()),
        (StatusCode::FORBIDDEN, Some("access_denied"))
    );
    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/create"),
            Some(&ana),
            json!({ "values": { "name": "Cliente de Ana" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn permissions_explain_simulate_and_hide_fields() {
    let server = TestServer::start("api_permissions").await;
    let admin = server.login("admin", "admin-password").await;
    let (_, session, _) = server
        .call("GET", "/api/v1/session", Some(&admin), json!(null))
        .await;
    let admin_id = session["user"]["id"].as_i64().unwrap();
    let models = "/api/v1/models";
    let internal_user = server.reference("base.group_user").await;
    let (_, ana, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/create"),
            Some(&admin),
            json!({ "values": { "name": "Ana", "login": "ana", "company_id": 1, "company_ids": [1], "group_ids": [internal_user] } }),
        )
        .await;
    let ana_id = ana["id"].as_i64().unwrap();
    server.set_password("ana", "ana-password").await;
    let (status, grant, _) = server
        .call(
            "POST",
            &format!("{models}/crisol.grant/create"),
            Some(&admin),
            json!({ "values": { "name": "Ana edits contacts", "model": "res.partner", "user_id": ana_id, "operations": "write" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{grant}");
    let (status, invalid, _) = server
        .call(
            "POST",
            &format!("{models}/crisol.grant/create"),
            Some(&admin),
            json!({ "values": { "name": "Broken", "model": "res.partner", "operations": "read", "domain": "[[\"nope\", \"=\", 1]]" } }),
        )
        .await;
    assert_eq!(
        (status, invalid["error"]["code"].as_str()),
        (StatusCode::UNPROCESSABLE_ENTITY, Some("validation"))
    );
    server
        .call(
            "POST",
            &format!("{models}/crisol.field.access/create"),
            Some(&admin),
            json!({ "values": { "model": "res.partner", "field": "vat", "user_id": ana_id, "level": "hidden" } }),
        )
        .await;
    let (_, partner, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/create"),
            Some(&admin),
            json!({ "values": { "name": "Acme", "vat": "20100" } }),
        )
        .await;
    let partner_id = partner["id"].as_i64().unwrap();

    let ana_cookie = server.login("ana", "ana-password").await;
    let (_, fields, _) = server
        .call(
            "GET",
            &format!("{models}/res.partner/fields"),
            Some(&ana_cookie),
            json!(null),
        )
        .await;
    assert!(
        fields.get("vat").is_none() && fields.get("name").is_some(),
        "hidden fields leave the metadata"
    );
    let (_, read, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/read"),
            Some(&ana_cookie),
            json!({ "ids": [partner_id], "fields": [] }),
        )
        .await;
    assert!(read["records"][0].get("vat").is_none());
    let (_, view, _) = server
        .call(
            "GET",
            &format!("{models}/res.partner/views/form"),
            Some(&ana_cookie),
            json!(null),
        )
        .await;
    assert!(
        !view.to_string().contains("\"vat\""),
        "hidden fields leave the views"
    );

    let (status, explained, _) = server
        .call(
            "POST",
            "/api/v1/permissions/explain",
            Some(&admin),
            json!({ "user_id": ana_id, "model": "res.currency", "operation": "create" }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{explained}");
    assert_eq!(
        (explained["decision"].as_str(), explained["reason"].as_str()),
        (Some("denied"), Some("no_grant"))
    );
    let (_, explained, _) = server
        .call(
            "POST",
            "/api/v1/permissions/explain",
            Some(&admin),
            json!({ "user_id": ana_id, "model": "res.partner", "operation": "write", "record_id": partner_id }),
        )
        .await;
    assert_eq!(
        (explained["decision"].as_str(), explained["reason"].as_str()),
        (Some("allowed"), Some("granted")),
        "{explained}"
    );
    let (status, _, _) = server
        .call(
            "POST",
            "/api/v1/permissions/explain",
            Some(&ana_cookie),
            json!({ "user_id": admin_id, "model": "res.partner", "operation": "read" }),
        )
        .await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "only permission readers explain"
    );
    let (_, simulated, _) = server
        .call(
            "POST",
            "/api/v1/permissions/simulate",
            Some(&admin),
            json!({ "user_id": ana_id, "models": ["res.partner", "res.currency"] }),
        )
        .await;
    assert_eq!(simulated["models"][0]["model"], "res.currency");
    assert_eq!(simulated["models"][1]["fields"], json!([["vat", "hidden"]]));
    let (status, session) = server
        .call_simulating("GET", "/api/v1/session", &admin, ana_id, json!(null))
        .await;
    assert_eq!(
        (status, session["user"]["login"].as_str()),
        (StatusCode::OK, Some("ana"))
    );

    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/export"),
            Some(&ana_cookie),
            json!({ "ids": [partner_id], "fields": ["name"] }),
        )
        .await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "exporting needs the export privilege"
    );
    let (status, exported, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/export"),
            Some(&admin),
            json!({ "ids": [partner_id], "fields": ["name"] }),
        )
        .await;
    assert_eq!(
        (status, exported["records"][0]["name"].as_str()),
        (StatusCode::OK, Some("Acme"))
    );
    let (_, operations, _) = server
        .call(
            "GET",
            "/api/v1/permissions/operations/res.partner",
            Some(&admin),
            json!(null),
        )
        .await;
    assert!(
        operations
            .as_array()
            .unwrap()
            .iter()
            .any(|operation| operation["name"] == "archive")
    );
    let (_, privileges, _) = server
        .call(
            "GET",
            "/api/v1/permissions/privileges",
            Some(&ana_cookie),
            json!(null),
        )
        .await;
    assert!(
        privileges["categories"]
            .as_array()
            .is_some_and(|categories| categories.len() >= 3),
        "{privileges}"
    );
    let (status, review, _) = server
        .call(
            "GET",
            &format!("/api/v1/permissions/grants/{}/review", grant["id"]),
            Some(&admin),
            json!(null),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{review}");
    assert!(review["uses_index"].is_boolean());
    let (_, history, _) = server
        .call(
            "POST",
            &format!("{models}/audit.log/search_read"),
            Some(&admin),
            json!({ "domain": [["model", "=", "crisol.grant"]], "fields": ["operation"] }),
        )
        .await;
    assert_eq!(
        history["total"], 1,
        "permission changes are in the audit log"
    );
}

#[tokio::test]
async fn explain_access_answers_an_administrator_about_another_user() {
    let server = TestServer::start("api_access_explain").await;
    let cookie = server.login("admin", "admin-password").await;
    let models = "/api/v1/models";
    let (_, user, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/create"),
            Some(&cookie),
            json!({ "values": { "name": "Eva", "login": "eva" } }),
        )
        .await;
    let (_, partner_model, _) = server
        .call(
            "POST",
            &format!("{models}/ir.model/search_read"),
            Some(&cookie),
            json!({ "domain": [["model", "=", "res.partner"]], "fields": ["id"], "limit": 1 }),
        )
        .await;
    let (status, wizard, _) = server
        .call(
            "POST",
            &format!("{models}/crisol.access.explain/create"),
            Some(&cookie),
            json!({ "values": { "user_id": user["id"], "model_id": partner_model["records"][0]["id"], "operation": "write" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{wizard}");
    let (status, explained, _) = server
        .call(
            "POST",
            &format!("{models}/crisol.access.explain/call/action_explain"),
            Some(&cookie),
            json!({ "ids": [wizard["id"]], "arguments": {} }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{explained}");
    let (_, result, _) = server
        .call(
            "POST",
            &format!("{models}/crisol.access.explain/read"),
            Some(&cookie),
            json!({ "ids": [wizard["id"]], "fields": ["decision", "reason"] }),
        )
        .await;
    assert_eq!(
        result["records"][0]["decision"], "denied",
        "the wizard is the administrator's while it explains another user: {result}"
    );
}

#[tokio::test]
async fn seeing_as_another_user_is_logged_read_only_and_bounded() {
    let server = TestServer::start("api_see_as").await;
    let admin = server.login("admin", "admin-password").await;
    let models = "/api/v1/models";
    let internal_user = server.reference("base.group_user").await;
    let (_, payroll, _) = server
        .call(
            "POST",
            &format!("{models}/res.groups/create"),
            Some(&admin),
            json!({ "values": { "name": "Payroll" } }),
        )
        .await;
    let mut users = Vec::new();
    for (login, groups) in [
        ("bob", vec![internal_user]),
        (
            "carla",
            vec![internal_user, payroll["id"].as_i64().unwrap()],
        ),
    ] {
        let (_, user, _) = server
            .call(
                "POST",
                &format!("{models}/res.users/create"),
                Some(&admin),
                json!({ "values": { "name": login, "login": login, "company_id": 1, "company_ids": [1], "group_ids": groups } }),
            )
            .await;
        users.push(user["id"].as_i64().unwrap());
    }
    let (bob, carla) = (users[0], users[1]);
    server.set_password("bob", "bob-password").await;

    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/call/action_see_as"),
            Some(&admin),
            json!({ "ids": [bob], "arguments": {} }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (_, audit, _) = server
        .call(
            "POST",
            &format!("{models}/audit.log/search_read"),
            Some(&admin),
            json!({ "domain": [["operation", "=", "simulate"]], "fields": ["record_ids", "user_id"] }),
        )
        .await;
    assert_eq!(audit["records"][0]["record_ids"], json!([bob]), "{audit}");

    let (status, _) = server
        .call_simulating(
            "POST",
            &format!("{models}/res.partner/create"),
            &admin,
            bob,
            json!({ "values": { "name": "Simulated" } }),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "bob may not create contacts");
    let (status, _) = server
        .call_simulating(
            "POST",
            &format!("{models}/res.users/write"),
            &admin,
            bob,
            json!({ "ids": [bob], "values": { "signature": "<p>Simulated</p>" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "a simulated write is tried...");
    let (_, read, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/read"),
            Some(&admin),
            json!({ "ids": [bob], "fields": ["signature"] }),
        )
        .await;
    assert_eq!(
        read["records"][0]["signature"],
        json!(false),
        "...and rolled back"
    );
    let (status, refused) = server
        .call_simulating(
            "POST",
            &format!("{models}/res.users/call/preference_save"),
            &admin,
            bob,
            json!({ "ids": [bob], "arguments": {} }),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let (status, _) = server
        .call_simulating("GET", "/api/v1/session", &admin, carla, json!(null))
        .await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "carla has a group the administrator lacks"
    );
    let bob_cookie = server.login("bob", "bob-password").await;
    let (status, _) = server
        .call_simulating("GET", "/api/v1/session", &bob_cookie, carla, json!(null))
        .await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "only permission readers see as others"
    );
}
