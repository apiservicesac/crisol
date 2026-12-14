use crate::support::TestServer;
use axum::http::StatusCode;
use serde_json::{Value, json};

#[tokio::test]
async fn crud_with_translations_and_hidden_secrets() {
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
    let (_, rate_fields, _) = server
        .call(
            "GET",
            &format!("{models}/res.currency.rate/fields"),
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(
        rate_fields["company_rate"]["digits"],
        json!([16, 12]),
        "the digits of a field come with its description"
    );
    assert!(rate_fields["company_rate"].get("currency_field").is_none());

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
    assert!(
        created.get("record").is_none(),
        "a create without fields answers only the id"
    );
    let (status, answered, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/create"),
            Some(&cookie),
            json!({ "values": { "name": "Acme Read", "country_id": peru }, "fields": ["name", "country_id"] }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{answered}");
    assert_eq!(
        answered["record"],
        json!({ "id": answered["id"], "name": "Acme Read", "country_id": [peru, "Perú"] }),
        "a create with fields answers the created record, read in the same request"
    );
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
async fn read_group_counts_labels_and_domains() {
    let server = TestServer::start("api_group").await;
    let cookie = server.login("admin", "admin-password").await;
    let peru = server.country(&cookie, "PE").await;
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

    let (_, navigation, _) = server
        .call("GET", "/api/v1/navigation", Some(&cookie), json!(null))
        .await;
    let menus = &navigation["menus"];
    assert_eq!(menus[0]["icon"], "users");
    assert_eq!(menus[0]["children"][0]["icon"], Value::Null);
}

#[tokio::test]
async fn totals_are_exact_and_dates_group_by_month() {
    let server = TestServer::start("api_group_totals").await;
    let cookie = server.login("admin", "admin-password").await;
    let currency = server.reference("base.PEN").await;
    let models = "/api/v1/models/res.currency.rate";
    for (date, rate) in [
        ("1990-01-10", "0.1"),
        ("1990-02-10", "0.2"),
        ("1990-02-11", "0.4"),
    ] {
        let (status, created, _) = server
            .call(
                "POST",
                &format!("{models}/create"),
                Some(&cookie),
                json!({ "values": { "currency_id": currency, "name": date, "rate": rate } }),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{created}");
    }
    let group = async |groupby: &str, before: &str| {
        server
            .call(
                "POST",
                &format!("{models}/read_group"),
                Some(&cookie),
                json!({
                    "domain": [["currency_id", "=", currency], ["name", "<", before]],
                    "groupby": groupby,
                    "aggregates": ["rate"]
                }),
            )
            .await
    };
    let (status, by_day, _) = group("name:day", "1990-02-11").await;
    assert_eq!(status, StatusCode::OK, "{by_day}");
    assert_eq!(
        by_day["totals"],
        json!({ "count": 2, "aggregates": { "rate": "0.3" } })
    );
    let (_, by_month, _) = group("name", "1991-01-01").await;
    let february = &by_month["groups"][1];
    assert_eq!(february["label"], "1990-02");
    assert_eq!(february["aggregates"]["rate"], "0.6");
    assert_eq!(
        february["domain"],
        json!([["name", ">=", "1990-02-01"], ["name", "<", "1990-03-01"]])
    );
    assert_eq!(by_month["totals"]["aggregates"]["rate"], "0.7");
}

#[tokio::test]
async fn malformed_orders_and_groupings_are_bad_requests() {
    let server = TestServer::start("api_malformed_query").await;
    let cookie = server.login("admin", "admin-password").await;
    for (action, body) in [
        (
            "search_read",
            json!({ "domain": [], "order": "name sideways" }),
        ),
        (
            "read_group",
            json!({ "domain": [], "groupby": "create_date:era" }),
        ),
        (
            "read_group",
            json!({ "domain": [], "groupby": "city:month" }),
        ),
    ] {
        let (status, answer, _) = server
            .call(
                "POST",
                &format!("/api/v1/models/res.partner/{action}"),
                Some(&cookie),
                body,
            )
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
    }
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
async fn secrets_are_write_only() {
    let server = TestServer::start("api_secrets").await;
    let cookie = server.login("admin", "admin-password").await;
    let models = "/api/v1/models";
    let (status, server_record, _) = server
        .call(
            "POST",
            &format!("{models}/ir.mail_server/create"),
            Some(&cookie),
            json!({ "values": { "name": "Relay", "smtp_host": "smtp.example.com", "smtp_user": "relay", "smtp_pass": "smtp-secret-1" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{server_record}");
    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/ir.mail_server/write"),
            Some(&cookie),
            json!({ "ids": [server_record["id"]], "values": { "smtp_pass": "smtp-secret-2" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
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

#[tokio::test]
async fn copy_answers_the_new_records_in_order() {
    let server = TestServer::start("api_copy").await;
    let cookie = server.login("admin", "admin-password").await;
    let models = "/api/v1/models";
    let mut ids = Vec::new();
    for name in ["Andina Textiles", "Café Altura"] {
        let (_, created, _) = server
            .call(
                "POST",
                &format!("{models}/res.partner/create"),
                Some(&cookie),
                json!({ "values": { "name": name, "city": "Lima" } }),
            )
            .await;
        ids.push(created["id"].as_i64().unwrap());
    }
    let (status, copied, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/copy"),
            Some(&cookie),
            json!({ "ids": ids, "default": { "city": "Cusco" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{copied}");
    let copies: Vec<i64> = copied["ids"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_i64)
        .collect();
    assert_eq!(copies.len(), 2);
    assert!(copies.iter().all(|copy| !ids.contains(copy)));
    let (_, read, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/read"),
            Some(&cookie),
            json!({ "ids": copies, "fields": ["name", "city"] }),
        )
        .await;
    assert_eq!(read["records"][0]["name"], "Andina Textiles");
    assert_eq!(read["records"][1]["name"], "Café Altura");
    assert_eq!(read["records"][0]["city"], "Cusco");
}

#[tokio::test]
async fn combinations_name_each_many2one_from_its_own_model() {
    let server = TestServer::start("api_group_combinations").await;
    let cookie = server.login("admin", "admin-password").await;
    let models = "/api/v1/models";
    let (_, holding, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/create"),
            Some(&cookie),
            json!({ "values": { "name": "Holding Andina", "is_company": true } }),
        )
        .await;
    let holding = holding["id"].as_i64().unwrap();
    let (_, country, _) = server
        .call(
            "POST",
            &format!("{models}/res.country/read"),
            Some(&cookie),
            json!({ "ids": [holding], "fields": ["name"] }),
        )
        .await;
    let country_name = country["records"][0]["name"].as_str().unwrap().to_owned();
    let (_, child, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/create"),
            Some(&cookie),
            json!({ "values": { "name": "Ana Ruiz", "parent_id": holding, "country_id": holding } }),
        )
        .await;
    let (status, answer, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/read_group_combinations"),
            Some(&cookie),
            json!({ "domain": [["id", "=", child["id"]]], "groupby": ["parent_id", "country_id"] }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(
        answer["groups"][0]["labels"],
        json!(["Holding Andina", country_name])
    );
    assert_eq!(
        answer["groups"][0]["values"][1],
        json!([holding, country_name])
    );
}
