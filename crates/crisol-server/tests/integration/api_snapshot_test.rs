use chrono::Utc;
use crisol_core::FieldValues;
use crisol_module_auth_totp::services::{Base32, Totp};
use serde_json::{Value, json};

use crate::support::{ApiAnswer, JsonSnapshot, SnapshotServer};

struct SnapshotSession {
    server: SnapshotServer,
    cookie: String,
}

impl SnapshotSession {
    async fn of(server: SnapshotServer, login: &str, password: &str) -> Self {
        let cookie = server.client.login(login, password).await;
        Self { server, cookie }
    }

    async fn admin(name: &str) -> Self {
        Self::of(
            SnapshotServer::start(name).await,
            "admin",
            SnapshotServer::ADMIN_PASSWORD,
        )
        .await
    }

    async fn exchange(&self, method: &str, path: &str, body: Value) -> ApiAnswer {
        self.server
            .client
            .exchange(method, path, Some(&self.cookie), body, &[])
            .await
    }

    async fn snapshot(&self, endpoint: &str, case: &str, method: &str, path: &str, body: Value) {
        let answer = self.exchange(method, path, body.clone()).await;
        JsonSnapshot::assert(
            endpoint,
            case,
            &Self::describe(method, path, &body),
            &answer,
        );
    }

    async fn snapshot_in_developer_mode(&self, endpoint: &str, case: &str, path: &str) {
        let answer = self
            .server
            .client
            .exchange(
                "GET",
                path,
                Some(&self.cookie),
                Value::Null,
                &[("x-crisol-debug", "1")],
            )
            .await;
        JsonSnapshot::assert(endpoint, case, &format!("GET {path} (debug)"), &answer);
    }

    fn describe(method: &str, path: &str, body: &Value) -> String {
        match body {
            Value::Null => format!("{method} {path}"),
            _ => format!("{method} {path} {body}"),
        }
    }

    async fn create(&self, model: &str, values: Value) -> i64 {
        let answer = self
            .exchange(
                "POST",
                &format!("/api/v1/models/{model}/create"),
                json!({ "values": values }),
            )
            .await;
        answer.json()["id"].as_i64().expect("created record")
    }
}

#[tokio::test]
async fn session_snapshots() {
    let server = SnapshotServer::start("api_snapshot_session").await;
    let refused = server
        .client
        .exchange(
            "POST",
            "/api/v1/session/login",
            None,
            json!({ "login": "admin", "password": "wrong-password" }),
            &[],
        )
        .await;
    JsonSnapshot::assert(
        "session",
        "login_refused",
        "POST /api/v1/session/login (wrong password)",
        &refused,
    );
    let anonymous = server
        .client
        .exchange("GET", "/api/v1/session", None, Value::Null, &[])
        .await;
    JsonSnapshot::assert("session", "anonymous", "GET /api/v1/session", &anonymous);
    let login = server
        .client
        .exchange(
            "POST",
            "/api/v1/session/login",
            None,
            json!({ "login": "demo", "password": SnapshotServer::DEMO_PASSWORD }),
            &[],
        )
        .await;
    JsonSnapshot::assert(
        "session",
        "login_demo",
        "POST /api/v1/session/login",
        &login,
    );
    let demo = SnapshotSession::of(server, "demo", SnapshotServer::DEMO_PASSWORD).await;
    demo.snapshot(
        "session",
        "current_demo",
        "GET",
        "/api/v1/session",
        Value::Null,
    )
    .await;
    let admin = SnapshotSession::of(demo.server, "admin", SnapshotServer::ADMIN_PASSWORD).await;
    admin
        .snapshot(
            "session",
            "current_admin",
            "GET",
            "/api/v1/session",
            Value::Null,
        )
        .await;
    admin
        .snapshot(
            "session",
            "logout",
            "POST",
            "/api/v1/session/logout",
            json!({}),
        )
        .await;
}

#[tokio::test]
async fn navigation_snapshots() {
    let admin = SnapshotSession::admin("api_snapshot_navigation").await;
    admin
        .snapshot(
            "navigation",
            "admin",
            "GET",
            "/api/v1/navigation",
            Value::Null,
        )
        .await;
    admin
        .snapshot_in_developer_mode("navigation", "admin_developer_mode", "/api/v1/navigation")
        .await;
    let demo = SnapshotSession::of(admin.server, "demo", SnapshotServer::DEMO_PASSWORD).await;
    demo.snapshot(
        "navigation",
        "demo",
        "GET",
        "/api/v1/navigation",
        Value::Null,
    )
    .await;
}

#[tokio::test]
async fn view_and_metadata_snapshots() {
    let admin = SnapshotSession::admin("api_snapshot_views").await;
    for (model, view_type) in [
        ("res.partner", "form"),
        ("res.partner", "list"),
        ("res.partner", "search"),
        ("res.users", "form"),
        ("res.config.settings", "form"),
    ] {
        admin
            .snapshot(
                "views",
                &format!("{}_{view_type}", model.replace('.', "_")),
                "GET",
                &format!("/api/v1/models/{model}/views/{view_type}"),
                Value::Null,
            )
            .await;
    }
    admin
        .snapshot_in_developer_mode(
            "views",
            "res_users_form_developer_mode",
            "/api/v1/models/res.users/views/form",
        )
        .await;
    admin
        .snapshot(
            "views",
            "res_users_preferences_form",
            "GET",
            "/api/v1/models/res.users/views/form?view=base.view_users_form_simple_modif",
            Value::Null,
        )
        .await;
    admin
        .snapshot(
            "records",
            "settings_onchange_new",
            "POST",
            "/api/v1/models/res.config.settings/onchange",
            json!({ "values": {} }),
        )
        .await;
    admin
        .snapshot(
            "fields",
            "res_partner",
            "GET",
            "/api/v1/models/res.partner/fields",
            Value::Null,
        )
        .await;
}

#[tokio::test]
async fn record_snapshots() {
    let demo = SnapshotSession::of(
        SnapshotServer::start("api_snapshot_records").await,
        "demo",
        SnapshotServer::DEMO_PASSWORD,
    )
    .await;
    let acme = demo
        .create(
            "res.partner",
            json!({ "name": "Acme", "is_company": true, "city": "Lima" }),
        )
        .await;
    demo.create(
        "res.partner",
        json!({ "name": "Ana Acme", "parent_id": acme, "email": "ana@acme.example" }),
    )
    .await;
    let records = "/api/v1/models/res.partner";
    demo.snapshot(
        "records",
        "create",
        "POST",
        &format!("{records}/create"),
        json!({ "values": { "name": "Beta", "city": "Cusco" } }),
    )
    .await;
    demo.snapshot(
        "records",
        "search_read",
        "POST",
        &format!("{records}/search_read"),
        json!({
            "domain": [["name", "ilike", "a"]],
            "fields": ["name", "parent_id", "email", "is_company", "city", "child_ids"],
            "order": "name",
            "limit": 10
        }),
    )
    .await;
    demo.snapshot(
        "records",
        "read",
        "POST",
        &format!("{records}/read"),
        json!({ "ids": [acme], "fields": [] }),
    )
    .await;
    demo.snapshot(
        "records",
        "write",
        "POST",
        &format!("{records}/write"),
        json!({ "ids": [acme], "values": { "city": "Arequipa" } }),
    )
    .await;
    demo.snapshot(
        "records",
        "name_search",
        "POST",
        &format!("{records}/name_search"),
        json!({ "query": "acme" }),
    )
    .await;
    demo.snapshot(
        "records",
        "onchange_new",
        "POST",
        &format!("{records}/onchange"),
        json!({ "values": {} }),
    )
    .await;
    demo.snapshot(
        "records",
        "read_group",
        "POST",
        &format!("{records}/read_group"),
        json!({ "domain": [["name", "ilike", "a"]], "groupby": "is_company", "aggregates": [] }),
    )
    .await;
    demo.snapshot(
        "records",
        "read_group_many2one",
        "POST",
        &format!("{records}/read_group"),
        json!({ "domain": [["name", "ilike", "a"]], "groupby": "parent_id", "aggregates": [] }),
    )
    .await;
    demo.snapshot(
        "records",
        "read_group_combinations",
        "POST",
        &format!("{records}/read_group_combinations"),
        json!({ "domain": [["name", "ilike", "a"]], "groupby": ["is_company", "parent_id"], "aggregates": [] }),
    )
    .await;
    demo.snapshot(
        "records",
        "read_group_combinations_totals",
        "POST",
        &format!("{records}/read_group_combinations"),
        json!({ "domain": [["name", "ilike", "a"]], "groupby": [], "aggregates": [] }),
    )
    .await;
    demo.snapshot(
        "records",
        "write_refused",
        "POST",
        "/api/v1/models/res.users/write",
        json!({ "ids": [demo.server.reference("base.user_admin").await], "values": { "name": "Not allowed" } }),
    )
    .await;
    demo.snapshot(
        "records",
        "unlink",
        "POST",
        &format!("{records}/unlink"),
        json!({ "ids": [acme] }),
    )
    .await;
}

#[tokio::test]
async fn permission_snapshots() {
    let admin = SnapshotSession::admin("api_snapshot_permissions").await;
    let demo_user = admin.server.user_id("demo").await;
    admin
        .snapshot(
            "permissions",
            "operations_res_partner",
            "GET",
            "/api/v1/permissions/operations/res.partner",
            Value::Null,
        )
        .await;
    admin
        .snapshot(
            "permissions",
            "explain",
            "POST",
            "/api/v1/permissions/explain",
            json!({ "user_id": demo_user, "model": "res.users", "operation": "write" }),
        )
        .await;
    admin
        .snapshot(
            "permissions",
            "simulate",
            "POST",
            "/api/v1/permissions/simulate",
            json!({ "user_id": demo_user, "models": ["res.partner", "res.users"] }),
        )
        .await;
    admin
        .snapshot(
            "permissions",
            "privileges",
            "GET",
            "/api/v1/permissions/privileges",
            Value::Null,
        )
        .await;
}

const CONTACT_REPORTS: &str = r#"<crisol>
    <template id="snapshot_contact_card_template"><t t-foreach="docs" t-as="doc"><h1 t-field="doc.name"/></t></template>
    <record id="snapshot_contact_card" model="ir.actions.report">
        <field name="name">Contact Card</field>
        <field name="model">res.partner</field>
        <field name="report_name">base.snapshot_contact_card_template</field>
        <field name="report_type">qweb-html</field>
        <field name="binding_model_id" ref="base.model_res_partner"/>
    </record>
    <record id="snapshot_company_card" model="ir.actions.report">
        <field name="name">Company Card</field>
        <field name="model">res.partner</field>
        <field name="report_name">base.snapshot_contact_card_template</field>
        <field name="binding_model_id" ref="base.model_res_partner"/>
        <field name="domain">[["is_company", "=", true]]</field>
    </record>
</crisol>"#;

#[tokio::test]
async fn report_snapshots() {
    let admin = SnapshotSession::admin("api_snapshot_reports").await;
    admin
        .server
        .load_base_data("views/snapshot_reports.xml", CONTACT_REPORTS)
        .await;
    let company = admin
        .create("res.partner", json!({ "name": "Acme", "is_company": true }))
        .await;
    let person = admin
        .create("res.partner", json!({ "name": "Ana <Lima>" }))
        .await;
    for (case, query) in [
        ("res_partner", "model=res.partner".to_owned()),
        (
            "res_partner_person",
            format!("model=res.partner&ids={person}"),
        ),
        (
            "res_partner_company",
            format!("model=res.partner&ids={company}"),
        ),
        ("res_users", "model=res.users".to_owned()),
    ] {
        admin
            .snapshot(
                "reports",
                case,
                "GET",
                &format!("/api/v1/reports?{query}"),
                Value::Null,
            )
            .await;
    }
    admin
        .snapshot(
            "reports",
            "print_html",
            "POST",
            "/api/v1/reports/print",
            json!({ "report": "base.snapshot_contact_card", "converter": "html", "ids": [person] }),
        )
        .await;
    admin
        .snapshot(
            "reports",
            "print_pdf_without_engine",
            "POST",
            "/api/v1/reports/print",
            json!({ "report": "base.snapshot_contact_card", "converter": "pdf", "ids": [person] }),
        )
        .await;
}

#[tokio::test]
async fn attachment_snapshots() {
    let demo = SnapshotSession::of(
        SnapshotServer::start("api_snapshot_attachments").await,
        "demo",
        SnapshotServer::DEMO_PASSWORD,
    )
    .await;
    let partner = demo
        .create("res.partner", json!({ "name": "Acme" }))
        .await
        .to_string();
    let uploaded = demo
        .server
        .client
        .upload(
            "/api/v1/attachments",
            &demo.cookie,
            &[("res_model", "res.partner"), ("res_id", &partner)],
            &[
                ("contract.pdf", b"%PDF-1.7 contract"),
                ("notes.txt", b"notes"),
            ],
        )
        .await;
    JsonSnapshot::assert(
        "attachments",
        "upload",
        "POST /api/v1/attachments (contract.pdf, notes.txt on a partner)",
        &uploaded,
    );
    demo.snapshot(
        "attachments",
        "search_read",
        "POST",
        "/api/v1/models/ir.attachment/search_read",
        json!({
            "domain": [["res_model", "=", "res.partner"]],
            "fields": ["name", "mimetype", "file_size", "res_model", "res_id", "type"],
            "order": "name"
        }),
    )
    .await;
}

#[tokio::test]
async fn second_factor_snapshots() {
    const SECRET: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
    let server = SnapshotServer::start("api_snapshot_second_factor").await;
    let mut environment = server.database.environment().await;
    environment
        .as_superuser(async |environment| {
            let demo = crisol_core::Domain::equal("login", json!("demo"));
            environment
                .search("res.users", &demo, &crisol_orm::SearchOptions::new())
                .await
                .unwrap()
                .write(environment, FieldValues::new().with("totp_secret", SECRET))
                .await
                .unwrap();
        })
        .await;
    environment.commit().await.unwrap();
    let login = server
        .client
        .exchange(
            "POST",
            "/api/v1/session/login",
            None,
            json!({ "login": "demo", "password": SnapshotServer::DEMO_PASSWORD }),
            &[],
        )
        .await;
    JsonSnapshot::assert(
        "second_factor",
        "login_pending",
        "POST /api/v1/session/login (a user with an authenticator)",
        &login,
    );
    let pending = login.cookie().expect("pending session cookie");
    let wrong = server
        .client
        .exchange(
            "POST",
            "/api/v1/session/mfa",
            Some(&pending),
            json!({ "code": "000000" }),
            &[],
        )
        .await;
    JsonSnapshot::assert(
        "second_factor",
        "code_refused",
        "POST /api/v1/session/mfa (wrong code)",
        &wrong,
    );
    let counter = u64::try_from(Utc::now().timestamp() / Totp::TIMESTEP).unwrap();
    let code = Totp::new(Base32::decode(SECRET).unwrap()).code(counter);
    let accepted = server
        .client
        .exchange(
            "POST",
            "/api/v1/session/mfa",
            Some(&pending),
            json!({ "code": code }),
            &[],
        )
        .await;
    JsonSnapshot::assert(
        "second_factor",
        "code_accepted",
        "POST /api/v1/session/mfa (current code)",
        &accepted,
    );
}

#[tokio::test]
async fn module_route_snapshots() {
    let server = SnapshotServer::start("api_snapshot_module_routes").await;
    let brand = server
        .client
        .exchange("GET", "/api/v1/web/company_brand", None, Value::Null, &[])
        .await;
    JsonSnapshot::assert(
        "module_routes",
        "company_brand",
        "GET /api/v1/web/company_brand",
        &brand,
    );
}
