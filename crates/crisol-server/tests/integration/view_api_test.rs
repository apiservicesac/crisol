use crate::support::TestServer;
use axum::http::StatusCode;
use crisol_core::FieldValues;
use crisol_orm::Environment;
use serde_json::{Value, json};

#[tokio::test]
async fn views_are_resolved_or_generated() {
    let server = TestServer::start("api_views").await;
    let cookie = server.login("admin", "admin-password").await;
    let (_, form, _) = server
        .call(
            "GET",
            "/api/v1/models/res.partner/views/form",
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(form["xml_id"], "base.view_partner_form");
    assert_eq!(form["arch"]["tag"], "form");
    assert_eq!(
        form["arch"]["attrs"]["string"], "Contactos",
        "views are translated term by term in the user's language"
    );
    let (_, generated, _) = server
        .call(
            "GET",
            "/api/v1/models/ir.sequence.date_range/views/form",
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(generated["xml_id"], Value::Null);
    assert_eq!(generated["arch"]["children"][0]["tag"], "sheet");
    for (view_type, tag) in [
        ("pivot", "pivot"),
        ("graph", "graph"),
        ("calendar", "calendar"),
        ("activity", "activity"),
    ] {
        let (status, view, _) = server
            .call(
                "GET",
                &format!("/api/v1/models/ir.sequence.date_range/views/{view_type}"),
                Some(&cookie),
                json!(null),
            )
            .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(view["arch"]["tag"], tag);
    }
    let (_, calendar, _) = server
        .call(
            "GET",
            "/api/v1/models/ir.sequence.date_range/views/calendar",
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(calendar["arch"]["attrs"]["date_start"], "date_from");
    let (status, _, _) = server
        .call(
            "GET",
            "/api/v1/models/res.partner/views/gantt",
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (_, named, _) = server
        .call(
            "GET",
            "/api/v1/models/res.partner/views/form?view=base.view_partner_form",
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(named["xml_id"], "base.view_partner_form");
    let (status, _, _) = server
        .call(
            "GET",
            "/api/v1/models/res.partner/views/form?view=base.view_users_form",
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(
        status,
        StatusCode::NOT_FOUND,
        "a view of another model is not found"
    );
}

#[tokio::test]
async fn action_buttons_name_their_action_by_id() {
    let server = TestServer::start("api_action_buttons").await;
    let form_view = server.reference("base.view_partner_form").await;
    let companies = server.reference("base.action_companies").await;
    let mut environment =
        Environment::begin(server.database.registry.clone(), &server.database.pool)
            .await
            .unwrap();
    environment
        .create(
            "ir.ui.view",
            vec![FieldValues::new()
                .with("name", "res.partner.form.buttons")
                .with("model", "res.partner")
                .with("inherit_id", form_view)
                .with(
                    "arch_db",
                    r#"<sheet position="inside"><button name="%(base.action_companies)d" type="action" string="Companies"/><button name="%(base.no_such_action)d" type="action" string="Gone"/></sheet>"#,
                )],
        )
        .await
        .unwrap();
    environment.commit().await.unwrap();
    let cookie = server.login("admin", "admin-password").await;
    let (_, form, _) = server
        .call(
            "GET",
            "/api/v1/models/res.partner/views/form",
            Some(&cookie),
            json!(null),
        )
        .await;
    let text = form.to_string();
    assert!(text.contains(&format!(r#""name":"{companies}""#)), "{text}");
    assert!(
        !text.contains("no_such_action") && !text.contains("Gone"),
        "{text}"
    );
}

#[tokio::test]
async fn general_settings_view_extends_the_settings_form() {
    let server = TestServer::start("api_general_settings").await;
    let users = server.reference("base.action_users").await;
    let cookie = server.login("admin", "admin-password").await;
    let (status, form, _) = server
        .call(
            "GET",
            "/api/v1/models/res.config.settings/views/form",
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(form["xml_id"], "base.res_config_settings_view_form");
    assert_eq!(form["arch"]["attrs"]["js_class"], "base_settings");
    let text = form.to_string();
    assert!(text.contains(r#""name":"general_settings""#), "{text}");
    assert!(text.contains(&format!(r#""name":"{users}""#)), "{text}");
    assert!(
        !text.contains("Manage Languages") && !text.contains("Administrar idiomas"),
        "developer mode only: {text}"
    );
    let (_, navigation, _) = server
        .call("GET", "/api/v1/navigation", Some(&cookie), json!(null))
        .await;
    let settings = navigation["actions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|action| action["xml_id"] == "base.action_general_configuration")
        .expect("the settings action");
    assert_eq!(settings["path"], "settings");
    assert_eq!(settings["view_modes"], json!(["form"]));
}

#[tokio::test]
async fn actions_expose_their_path_and_external_identifier() {
    let server = TestServer::start("api_action_paths").await;
    let cookie = server.login("admin", "admin-password").await;
    let (status, navigation, _) = server
        .call("GET", "/api/v1/navigation", Some(&cookie), json!(null))
        .await;
    assert_eq!(status, StatusCode::OK);
    let actions = navigation["actions"].as_array().unwrap();
    let contacts_id = &navigation["menus"][0]["children"][0]["action_id"];
    let contacts = actions
        .iter()
        .find(|action| &action["id"] == contacts_id)
        .expect("the contacts menu opens a listed action");
    assert_eq!(contacts["path"], "contacts");
    assert_eq!(contacts["xml_id"], "base.action_partners");
    assert_eq!(
        contacts["help"], "Cree un contacto en su libreta de direcciones.",
        "the help of the empty view is translated"
    );

    let sequences = actions
        .iter()
        .find(|action| action["xml_id"] == "base.action_sequences")
        .expect("sequences action");
    assert_eq!(
        (&sequences["path"], &sequences["model"]),
        (&json!("sequences"), &json!("ir.sequence"))
    );
    assert_eq!(
        (&sequences["target"], &sequences["binding_model"]),
        (&json!("current"), &json!(false)),
        "actions open in the main area unless their target is new, bound to no model"
    );

    let (status, body, _) = server
        .call(
            "POST",
            "/api/v1/models/ir.actions.act_window/create",
            Some(&cookie),
            json!({ "values": { "name": "Partners", "res_model": "res.partner", "path": "new" } }),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        body["error"]["message"], "'new' está reservado y no se puede usar como ruta.",
        "constraint messages reach the user in their language"
    );
}

#[tokio::test]
async fn technical_features_show_in_developer_mode_to_internal_users_only() {
    let server = TestServer::start("api_developer_mode").await;
    let admin = server.login("admin", "admin-password").await;
    let technical_features = server.reference("base.group_no_one").await;
    let internal_user = server.reference("base.group_user").await;
    let portal = server.reference("base.group_portal").await;
    let contacts = server.reference("base.action_partners").await;
    let models = "/api/v1/models";
    let create = |model: &str, values: Value| {
        let server = &server;
        let admin = admin.clone();
        let path = format!("{models}/{model}/create");
        async move {
            let (status, created, _) = server
                .call("POST", &path, Some(&admin), json!({ "values": values }))
                .await;
            assert_eq!(status, StatusCode::OK, "{created}");
            created["id"].as_i64().unwrap()
        }
    };
    let tools = create(
        "ir.ui.menu",
        json!({ "name": "Debug Tools", "sequence": 1 }),
    )
    .await;
    create(
        "ir.ui.menu",
        json!({ "name": "Debug Contacts", "parent_id": tools, "action_id": contacts, "group_ids": [technical_features] }),
    )
    .await;
    let shared = create(
        "ir.ui.menu",
        json!({ "name": "Shared Tools", "sequence": 2 }),
    )
    .await;
    create(
        "ir.ui.menu",
        json!({ "name": "Shared Contacts", "parent_id": shared, "action_id": contacts }),
    )
    .await;
    create(
        "ir.ui.menu",
        json!({ "name": "Shared Debug Contacts", "parent_id": shared, "action_id": contacts, "group_ids": [technical_features] }),
    )
    .await;
    for (login, group) in [("ana", internal_user), ("pablo", portal)] {
        create(
            "res.users",
            json!({ "name": login, "login": login, "company_id": 1, "company_ids": [1], "group_ids": [group] }),
        )
        .await;
        server
            .set_password(login, &format!("{login}-password"))
            .await;
    }
    let ana = server.login("ana", "ana-password").await;
    let pablo = server.login("pablo", "pablo-password").await;

    for cookie in [&admin, &ana] {
        let names = server.menu_names(cookie, false).await;
        assert!(
            !names.iter().any(|name| name.contains("Debug")),
            "without developer mode a menu whose children are all hidden is hidden too: {names:?}"
        );
        assert!(names.contains(&"Shared Contacts".to_owned()), "{names:?}");
        let names = server.menu_names(cookie, true).await;
        for expected in ["Debug Tools", "Debug Contacts", "Shared Debug Contacts"] {
            assert!(names.contains(&expected.to_owned()), "{names:?}");
        }
    }
    for developer_mode in [false, true] {
        let names = server.menu_names(&pablo, developer_mode).await;
        assert!(
            !names.iter().any(|name| name.contains("Debug")),
            "portal users have no Technical Features: {names:?}"
        );
    }
}

#[tokio::test]
async fn settings_menus_of_technical_features_need_developer_mode() {
    let server = TestServer::start("api_settings_menus").await;
    let admin = server.login("admin", "admin-password").await;
    let reserved = [
        "Técnico",
        "Traducciones",
        "Grupos",
        "Privilegios",
        "Secuencias",
        "Automatización",
        "Acciones planificadas",
        "Activadores de tareas programadas",
        "Trabajos",
    ];
    let names = server.menu_names(&admin, false).await;
    for expected in [
        "Ajustes",
        "Usuarios y compañías",
        "Usuarios",
        "Ajustes generales",
        "Contactos",
        "Monedas",
        "Aplicaciones",
        "Aplicaciones principales",
    ] {
        assert!(
            names.contains(&expected.to_owned()),
            "{expected}: {names:?}"
        );
    }
    for hidden in reserved {
        assert!(!names.contains(&hidden.to_owned()), "{hidden}: {names:?}");
    }
    let names = server.menu_names(&admin, true).await;
    for shown in reserved {
        assert!(names.contains(&shown.to_owned()), "{shown}: {names:?}");
    }
    assert_eq!(
        names.iter().filter(|name| *name == "Técnico").count(),
        1,
        "{names:?}"
    );
}

#[tokio::test]
async fn address_fields_follow_the_format_of_the_company_country() {
    let server = TestServer::start("api_address_format").await;
    let cookie = server.login("admin", "admin-password").await;
    let address_fields = |arch: &Value| -> Vec<String> {
        fn find(node: &Value, found: &mut Vec<String>) {
            if !found.is_empty() {
                return;
            }
            let is_address = node["attrs"]["class"]
                .as_str()
                .is_some_and(|classes| classes.contains("o_address_format"));
            if is_address {
                for child in node["children"].as_array().into_iter().flatten() {
                    if let Some(name) = child["attrs"]["name"].as_str() {
                        found.push(name.to_owned());
                    }
                }
                return;
            }
            for child in node["children"].as_array().into_iter().flatten() {
                find(child, found);
            }
        }
        let mut found = Vec::new();
        find(arch, &mut found);
        found
    };
    for (code, expected) in [
        (
            "ES",
            ["street", "street2", "zip", "city", "state_id", "country_id"],
        ),
        (
            "US",
            ["street", "street2", "city", "state_id", "zip", "country_id"],
        ),
    ] {
        let country = server.country(&cookie, code).await;
        let (status, _, _) = server
            .call(
                "POST",
                "/api/v1/models/res.company/write",
                Some(&cookie),
                json!({ "ids": [1], "values": { "country_id": country } }),
            )
            .await;
        assert_eq!(status, StatusCode::OK);
        let (_, form, _) = server
            .call(
                "GET",
                "/api/v1/models/res.partner/views/form",
                Some(&cookie),
                json!(null),
            )
            .await;
        assert_eq!(address_fields(&form["arch"]), expected, "{code}");
    }
    let (_, form, _) = server
        .call(
            "GET",
            "/api/v1/models/res.partner/views/form",
            Some(&cookie),
            json!(null),
        )
        .await;
    let vat_label = |node: &Value| -> Option<String> {
        fn find(node: &Value) -> Option<String> {
            if node["tag"] == "field" && node["attrs"]["name"] == "vat" {
                return node["attrs"]["string"].as_str().map(str::to_owned);
            }
            node["children"].as_array()?.iter().find_map(find)
        }
        find(node)
    };
    assert_eq!(
        vat_label(&form["arch"]).as_deref(),
        None,
        "the United States have no tax ID label"
    );
    let peru = server.country(&cookie, "PE").await;
    server
        .call(
            "POST",
            "/api/v1/models/res.company/write",
            Some(&cookie),
            json!({ "ids": [1], "values": { "country_id": peru } }),
        )
        .await;
    let (_, form, _) = server
        .call(
            "GET",
            "/api/v1/models/res.partner/views/form",
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(
        vat_label(&form["arch"]).as_deref(),
        Some("RUC"),
        "the tax ID is called as the company's country does"
    );
}

#[tokio::test]
async fn groups_with_an_exclamation_mark_are_for_users_without_the_group() {
    let server = TestServer::start("api_excluded_groups").await;
    let admin = server.login("admin", "admin-password").await;
    let plain = server
        .view_field_names(&admin, "base.module.uninstall", "form", false)
        .await;
    assert!(
        plain.contains(&"summary".to_owned()) && !plain.contains(&"name".to_owned()),
        "a field for users without a group shows outside developer mode: {plain:?}"
    );
    let technical = server
        .view_field_names(&admin, "base.module.uninstall", "form", true)
        .await;
    assert!(
        technical.contains(&"name".to_owned()) && !technical.contains(&"summary".to_owned()),
        "developer mode shows the technical name instead of the summary: {technical:?}"
    );
}

#[tokio::test]
async fn activating_a_language_loads_the_terms_of_every_module() {
    let server = TestServer::start("api_language").await;
    let cookie = server.login("admin", "admin-password").await;
    let peru = server.country(&cookie, "PE").await;
    let models = "/api/v1/models";
    let (_, languages, _) = server
        .call(
            "POST",
            &format!("{models}/res.lang/search_read"),
            Some(&cookie),
            json!({ "domain": [["code", "=", "es_MX"], ["active", "=", false]], "fields": ["code"] }),
        )
        .await;
    let mexican = languages["records"][0]["id"]
        .as_i64()
        .expect("es_MX is inactive");
    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/res.lang/write"),
            Some(&cookie),
            json!({ "ids": [mexican], "values": { "active": true } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/write"),
            Some(&cookie),
            json!({ "ids": [1], "values": { "lang": "es_MX" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (_, found, _) = server
        .call(
            "POST",
            &format!("{models}/res.country/read"),
            Some(&cookie),
            json!({ "ids": [peru], "fields": ["name"] }),
        )
        .await;
    assert_eq!(found["records"][0]["name"], "Perú");
    let (_, fields, _) = server
        .call(
            "GET",
            &format!("{models}/res.currency.rate/fields"),
            Some(&cookie),
            json!(null),
        )
        .await;
    let (_, country_fields, _) = server
        .call(
            "GET",
            &format!("{models}/res.country/fields"),
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(
        (
            &country_fields["state_ids"]["relation"],
            &country_fields["state_ids"]["relation_field"]
        ),
        (&json!("res.country.state"), &json!("country_id")),
        "one2many fields name the many2one pointing back"
    );
    assert_eq!(
        country_fields["name_position"]["selection"][0],
        json!(["before", "Antes de la dirección"]),
        "selection labels are ir.model.fields.selection records"
    );
    assert_eq!(
        fields["company_id"]["help"],
        "Compañía que usa la tasa; vacío significa todas las compañías",
        "es_MX reads es.po, then es_419.po"
    );
}
