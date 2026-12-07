use crate::support::TestServer;
use axum::http::StatusCode;
use serde_json::{Value, json};

#[tokio::test]
async fn crud_with_audit_translations_and_hidden_secrets() {
    let server = TestServer::start("api_crud").await;
    let cookie = server.login("admin", "admin-password").await;
    let peru = server.country(&cookie, "PE").await;
    let models = "/api/v1/models";
    let (_, fields, _) = server
        .call(
            "GET",
            &format!("{models}/res.partner/fields"),
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(
        fields["city"]["string"], "Ciudad",
        "labels are ir.model.fields records translated to the user's language"
    );
    let (_, user_fields, _) = server
        .call(
            "GET",
            &format!("{models}/res.users/fields"),
            Some(&cookie),
            json!(null),
        )
        .await;
    assert!(user_fields.get("password_hash").is_none());

    let (status, created, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/create"),
            Some(&cookie),
            json!({ "values": { "name": "Acme", "country_id": peru } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{created}");
    let id = created["id"].as_i64().unwrap();
    let (_, found, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/search_read"),
            Some(&cookie),
            json!({ "domain": [["name", "=", "Acme"]], "fields": ["name", "country_id"] }),
        )
        .await;
    assert_eq!(found["total"], 1);
    assert_eq!(
        found["records"][0]["country_id"],
        json!([peru, "Perú"]),
        "country names are translated records"
    );

    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/write"),
            Some(&cookie),
            json!({ "ids": [id], "values": { "city": "Lima" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (_, audit, _) = server
        .call(
            "POST",
            &format!("{models}/audit.log/search_read"),
            Some(&cookie),
            json!({ "domain": [["model", "=", "res.partner"]], "fields": ["operation", "record_ids"] }),
        )
        .await;
    let operations: Vec<&str> = audit["records"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|entry| entry["record_ids"] == json!([id]))
        .filter_map(|entry| entry["operation"].as_str())
        .collect();
    assert_eq!(operations, ["write", "create"], "{audit}");

    let (_, users, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/read"),
            Some(&cookie),
            json!({ "ids": [1] }),
        )
        .await;
    assert!(users["records"][0].get("password_hash").is_none());
    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/write"),
            Some(&cookie),
            json!({ "ids": [1], "values": { "password_hash": "x" } }),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn read_group_and_history_with_old_and_new_values() {
    let server = TestServer::start("api_group_history").await;
    let cookie = server.login("admin", "admin-password").await;
    let peru = server.country(&cookie, "PE").await;
    let united_states = server.country(&cookie, "US").await;
    let models = "/api/v1/models";
    for (name, city) in [
        ("Acme", "Lima"),
        ("Beta", "Lima"),
        ("Gamma", "Cusco"),
        ("Delta", ""),
    ] {
        let mut values = json!({ "name": name, "country_id": peru });
        if !city.is_empty() {
            values["city"] = json!(city);
        }
        server
            .call(
                "POST",
                &format!("{models}/res.partner/create"),
                Some(&cookie),
                json!({ "values": values }),
            )
            .await;
    }
    let (status, grouped, _) = server
        .call("POST", &format!("{models}/res.partner/read_group"), Some(&cookie), json!({ "domain": [["name", "in", ["Acme", "Beta", "Gamma", "Delta"]]], "groupby": "city" }))
        .await;
    assert_eq!(status, StatusCode::OK, "{grouped}");
    let labels: Vec<(&str, i64)> = grouped["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|group| {
            (
                group["label"].as_str().unwrap(),
                group["count"].as_i64().unwrap(),
            )
        })
        .collect();
    assert_eq!(labels, [("Cusco", 1), ("Lima", 2), ("Sin valor", 1)]);
    assert_eq!(
        grouped["groups"][1]["domain"],
        json!([["city", "=", "Lima"]])
    );
    assert_eq!(grouped["totals"]["count"], 4);
    let (_, by_country, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/read_group"),
            Some(&cookie),
            json!({ "domain": [["name", "=", "Acme"]], "groupby": "country_id" }),
        )
        .await;
    assert_eq!(by_country["groups"][0]["value"], json!([peru, "Perú"]));

    let (_, found, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/search_read"),
            Some(&cookie),
            json!({ "domain": [["name", "=", "Acme"]], "fields": ["name"] }),
        )
        .await;
    let id = found["records"][0]["id"].as_i64().unwrap();
    server.call("POST", &format!("{models}/res.partner/write"), Some(&cookie), json!({ "ids": [id], "values": { "city": "Arequipa", "country_id": united_states, "is_company": true } })).await;
    server
        .call(
            "POST",
            &format!("{models}/res.partner/write"),
            Some(&cookie),
            json!({ "ids": [id], "values": { "city": "Arequipa" } }),
        )
        .await;
    let (status, history, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/history"),
            Some(&cookie),
            json!({ "id": id }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{history}");
    let entries = history["entries"].as_array().unwrap();
    assert_eq!(
        entries.len(),
        2,
        "the second write changed nothing and is not recorded: {history}"
    );
    assert_eq!(entries[0]["operation"], "write");
    assert_eq!(entries[0]["user"], json!([1, "Administrator"]));
    let changes = entries[0]["changes"].as_array().unwrap();
    let city = changes
        .iter()
        .find(|change| change["field"] == "city")
        .unwrap();
    assert_eq!(
        (
            city["label"].as_str(),
            city["old"].as_str(),
            city["new"].as_str()
        ),
        (Some("Ciudad"), Some("Lima"), Some("Arequipa"))
    );
    let country = changes
        .iter()
        .find(|change| change["field"] == "country_id")
        .unwrap();
    assert_eq!(
        (country["old"].as_str(), country["new"].as_str()),
        (Some("Perú"), Some("Estados Unidos"))
    );
    let company = changes
        .iter()
        .find(|change| change["field"] == "is_company")
        .unwrap();
    assert_eq!(
        (company["old"].as_str(), company["new"].as_str()),
        (Some("No"), Some("Sí"))
    );
    assert_eq!(entries[1]["operation"], "create");

    let (_, menus, _) = server
        .call("GET", "/api/v1/menus", Some(&cookie), json!(null))
        .await;
    assert_eq!(menus[0]["icon"], "users");
    assert_eq!(menus[0]["children"][0]["icon"], Value::Null);
}

#[tokio::test]
async fn onchange_recomputes_the_computed_fields_of_a_form() {
    let server = TestServer::start("api_onchange").await;
    let cookie = server.login("admin", "admin-password").await;
    let (status, body, _) = server
        .call(
            "POST",
            "/api/v1/models/res.partner/onchange",
            Some(&cookie),
            json!({
                "values": { "id": false, "name": "Acme Corp", "is_company": true, "type": "contact" },
                "field": "name"
            }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["values"]["complete_name"], "Acme Corp");
    assert_eq!(body["values"]["commercial_company_name"], "Acme Corp");
    assert!(
        body["values"].get("name").is_none(),
        "only what changed comes back"
    );
    let (_, fields, _) = server
        .call(
            "GET",
            "/api/v1/models/res.partner/fields",
            Some(&cookie),
            json!(null),
        )
        .await;
    let (_, new_record, _) = server
        .call(
            "POST",
            "/api/v1/models/res.partner/onchange",
            Some(&cookie),
            json!({ "values": { "is_company": true } }),
        )
        .await;
    assert_eq!(new_record["values"]["company_type"], "company");
    assert_eq!(new_record["values"]["lang"], "es_PE");
    assert_eq!(new_record["values"]["type"], "contact");
    assert_eq!(new_record["values"]["active"], true);
    assert_eq!(fields["complete_name"]["store"], true);
    assert!(
        fields["complete_name"]["depends"]
            .as_array()
            .unwrap()
            .contains(&json!("name"))
    );
}

#[tokio::test]
async fn an_active_test_false_context_finds_archived_records_too() {
    let server = TestServer::start("api_active_test").await;
    let cookie = server.login("admin", "admin-password").await;
    let models = "/api/v1/models/res.currency";
    let euro = json!([["name", "=", "EUR"]]);
    let (_, found, _) = server
        .call(
            "POST",
            &format!("{models}/search_read"),
            Some(&cookie),
            json!({ "domain": euro, "fields": ["name"], "context": { "active_test": false } }),
        )
        .await;
    server
        .call(
            "POST",
            &format!("{models}/write"),
            Some(&cookie),
            json!({ "ids": [found["records"][0]["id"]], "values": { "active": false } }),
        )
        .await;
    let (_, hidden, _) = server
        .call(
            "POST",
            &format!("{models}/search_read"),
            Some(&cookie),
            json!({ "domain": euro, "fields": ["name"] }),
        )
        .await;
    assert_eq!(hidden["total"], 0, "archived currencies are left out");
    let (_, shown, _) = server
        .call(
            "POST",
            &format!("{models}/search_read"),
            Some(&cookie),
            json!({ "domain": euro, "fields": ["name"], "context": { "active_test": false } }),
        )
        .await;
    assert_eq!(shown["total"], 1);
    let (_, groups, _) = server
        .call(
            "POST",
            &format!("{models}/read_group"),
            Some(&cookie),
            json!({ "domain": euro, "groupby": "active", "context": { "active_test": false } }),
        )
        .await;
    assert_eq!(groups["groups"][0]["count"], 1);
}

#[tokio::test]
async fn unlink_import_and_database_constraints_answer_over_http() {
    let server = TestServer::start("api_unlink_import").await;
    let cookie = server.login("admin", "admin-password").await;
    let models = "/api/v1/models";
    let (status, imported, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/import"),
            Some(&cookie),
            json!({ "rows": [{ "name": "Imported A" }, { "name": "Imported B" }] }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{imported}");
    let ids = imported["ids"].as_array().unwrap().clone();
    assert_eq!(ids.len(), 2);
    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/unlink"),
            Some(&cookie),
            json!({ "ids": [ids[0]] }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (_, remaining, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/search_read"),
            Some(&cookie),
            json!({ "domain": [["name", "like", "Imported"]], "fields": ["name"] }),
        )
        .await;
    assert_eq!(remaining["records"][0]["id"], ids[1]);
    assert_eq!(remaining["total"], 1);

    let (_, audit, _) = server
        .call(
            "POST",
            &format!("{models}/audit.log/search_read"),
            Some(&cookie),
            json!({ "fields": ["operation", "method", "changes"] }),
        )
        .await;
    let logged = audit["records"].to_string();
    assert!(
        logged.contains("\"unlink\"") && logged.contains("Imported A"),
        "{logged}"
    );

    let (status, duplicated, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/create"),
            Some(&cookie),
            json!({ "values": { "name": "Second admin", "login": "admin" } }),
        )
        .await;
    assert_eq!(
        (status, duplicated["error"]["code"].as_str()),
        (StatusCode::UNPROCESSABLE_ENTITY, Some("validation")),
        "a unique violation (23505) is a validation error: {duplicated}"
    );
    let (_, country, _) = server
        .call(
            "POST",
            &format!("{models}/res.country/create"),
            Some(&cookie),
            json!({ "values": { "name": "Testland", "code": "XZ" } }),
        )
        .await;
    assert!(country["id"].is_i64(), "{country}");
    server
        .call(
            "POST",
            &format!("{models}/res.partner/create"),
            Some(&cookie),
            json!({ "values": { "name": "Testlander", "country_id": country["id"] } }),
        )
        .await;
    let (status, used, _) = server
        .call(
            "POST",
            &format!("{models}/res.country/unlink"),
            Some(&cookie),
            json!({ "ids": [country["id"]] }),
        )
        .await;
    assert_eq!(
        (status, used["error"]["code"].as_str()),
        (StatusCode::UNPROCESSABLE_ENTITY, Some("validation")),
        "a foreign key violation (23503) is a validation error: {used}"
    );

    let (_, tag, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner.category/create"),
            Some(&cookie),
            json!({ "values": { "name": "VIP" } }),
        )
        .await;
    let (status, tagged, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/write"),
            Some(&cookie),
            json!({ "ids": [ids[1]], "values": { "category_id": [tag["id"], tag["id"]] } }),
        )
        .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "repeated many2many ids link once: {tagged}"
    );
    let (_, read, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/read"),
            Some(&cookie),
            json!({ "ids": [ids[1]], "fields": ["category_id"] }),
        )
        .await;
    assert_eq!(read["records"][0]["category_id"], json!([tag["id"]]));
}

#[tokio::test]
async fn the_audit_log_never_keeps_passwords_or_secrets() {
    let server = TestServer::start("api_audit_secrets").await;
    let cookie = server.login("admin", "admin-password").await;
    let (_, session, _) = server
        .call("GET", "/api/v1/session", Some(&cookie), json!(null))
        .await;
    let admin = session["user"]["id"].as_i64().unwrap();
    let models = "/api/v1/models";
    let (_, asked, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/call/preference_change_password"),
            Some(&cookie),
            json!({ "ids": [admin], "arguments": {} }),
        )
        .await;
    server
        .call(
            "POST",
            &format!("{models}/res.users.identitycheck/call/run_check"),
            Some(&cookie),
            json!({ "ids": [asked["result"]["res_id"]], "arguments": { "password": "admin-password" } }),
        )
        .await;
    let (_, wizard, _) = server
        .call(
            "POST",
            &format!("{models}/change.password.own/create"),
            Some(&cookie),
            json!({ "values": {} }),
        )
        .await;
    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/change.password.own/call/change_password"),
            Some(&cookie),
            json!({
                "ids": [wizard["id"]],
                "arguments": { "new_password": "new-secret-1", "confirm_password": "new-secret-1" }
            }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (status, server_record, _) = server
        .call(
            "POST",
            &format!("{models}/ir.mail_server/create"),
            Some(&cookie),
            json!({ "values": { "name": "Relay", "smtp_host": "smtp.example.com", "smtp_user": "relay", "smtp_pass": "smtp-secret-1" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{server_record}");
    let (_, read, _) = server
        .call(
            "POST",
            &format!("{models}/ir.mail_server/read"),
            Some(&cookie),
            json!({ "ids": [server_record["id"]], "fields": ["smtp_user", "smtp_pass", "smtp_encryption"] }),
        )
        .await;
    let relay = &read["records"][0];
    assert_eq!(relay["smtp_user"], "relay");
    assert!(
        relay.get("smtp_pass").is_none(),
        "the password is write-only: {relay}"
    );
    assert_eq!(
        relay["smtp_encryption"], "starttls_strict",
        "TLS with a checked certificate by default"
    );
    server
        .call(
            "POST",
            &format!("{models}/ir.mail_server/write"),
            Some(&cookie),
            json!({ "ids": [server_record["id"]], "values": { "smtp_pass": "smtp-secret-2" } }),
        )
        .await;
    let (status, parameter, _) = server
        .call(
            "POST",
            &format!("{models}/ir.config_parameter/create"),
            Some(&cookie),
            json!({ "values": { "key": "sms.http.auth_header", "value": "Bearer gateway-secret-1" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{parameter}");
    server
        .call(
            "POST",
            &format!("{models}/ir.config_parameter/write"),
            Some(&cookie),
            json!({ "ids": [parameter["id"]], "values": { "value": "Bearer gateway-secret-2" } }),
        )
        .await;

    let (status, secret_rows, _) = server
        .call(
            "POST",
            &format!("{models}/ir.config_parameter/import"),
            Some(&cookie),
            json!({ "rows": [{ "key": "l10n_pe.lookup_api_key", "value": "imported-secret" }] }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{secret_rows}");
    let (_, audit, _) = server
        .call(
            "POST",
            &format!("{models}/audit.log/search_read"),
            Some(&cookie),
            json!({ "fields": ["model", "method", "changes"] }),
        )
        .await;
    let logged = audit["records"].to_string();
    for secret in [
        "imported-secret",
        "admin-password",
        "new-secret-1",
        "smtp-secret-1",
        "smtp-secret-2",
        "gateway-secret-1",
        "gateway-secret-2",
    ] {
        assert!(
            !logged.contains(secret),
            "`{secret}` is in the audit log: {logged}"
        );
    }
    assert!(
        logged.contains("change_password") && logged.contains("smtp.example.com"),
        "the entries themselves are kept: {logged}"
    );
}

#[tokio::test]
async fn favorites_are_private_or_shared() {
    let server = TestServer::start("api_favorites").await;
    let admin = server.login("admin", "admin-password").await;
    let internal_user = server.reference("base.group_user").await;
    let models = "/api/v1/models";
    for login in ["ana", "bob"] {
        let (status, created, _) = server
            .call(
                "POST",
                &format!("{models}/res.users/create"),
                Some(&admin),
                json!({ "values": { "name": login, "login": login, "company_id": 1, "company_ids": [1], "group_ids": [internal_user] } }),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{created}");
        server.set_password(login, "user-password").await;
    }
    let ana = server.login("ana", "user-password").await;
    let bob = server.login("bob", "user-password").await;
    let (_, session, _) = server
        .call("GET", "/api/v1/session", Some(&ana), json!(null))
        .await;
    let ana_id = session["user"]["id"].as_i64().unwrap();
    for (name, users) in [("Mine", json!([ana_id])), ("Everyone's", json!([]))] {
        let (status, created, _) = server
            .call(
                "POST",
                &format!("{models}/ir.filters/create"),
                Some(&ana),
                json!({ "values": { "name": name, "model_id": "res.partner", "domain": "[[\"is_company\", \"=\", true]]", "user_ids": users } }),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{created}");
    }
    let names = |found: &Value| -> Vec<String> {
        found["records"]
            .as_array()
            .unwrap()
            .iter()
            .map(|record| record["name"].as_str().unwrap().to_owned())
            .collect()
    };
    let request = json!({ "domain": [["model_id", "=", "res.partner"]], "fields": ["name"], "order": "name" });
    let (_, mine, _) = server
        .call(
            "POST",
            &format!("{models}/ir.filters/search_read"),
            Some(&ana),
            request.clone(),
        )
        .await;
    assert_eq!(names(&mine), ["Everyone's", "Mine"]);
    let (_, theirs, _) = server
        .call(
            "POST",
            &format!("{models}/ir.filters/search_read"),
            Some(&bob),
            request,
        )
        .await;
    assert_eq!(
        names(&theirs),
        ["Everyone's"],
        "private favorites stay private"
    );
}
