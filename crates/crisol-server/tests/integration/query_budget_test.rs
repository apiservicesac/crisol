use axum::http::StatusCode;
use crisol_testkit::QueryBudget;
use serde_json::{Value, json};

use crate::api_test::TestServer;

/// Contacts the list and write budgets are checked with.
const RECORDS: usize = 100;

impl TestServer {
    /// Statements of one request, with its answer.
    async fn measured(&self, method: &str, path: &str, cookie: Option<&str>, body: Value) -> u64 {
        let before = self.statistics.statements();
        let (status, answer, _) = self.call(method, path, cookie, body).await;
        assert_eq!(status, StatusCode::OK, "{path}: {answer}");
        self.statistics.statements() - before
    }

    /// An internal user who may edit contacts, logged in.
    async fn internal_user(&self, admin: &str) -> String {
        let internal_user = self.reference("base.group_user").await;
        let partner_manager = self.reference("base.group_partner_manager").await;
        let (status, created, _) = self
            .call(
                "POST",
                "/api/v1/models/res.users/create",
                Some(admin),
                json!({ "values": { "name": "Ana", "login": "ana", "company_id": 1, "company_ids": [1], "group_ids": [internal_user, partner_manager] } }),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{created}");
        self.set_password("ana", "ana-password").await;
        self.login("ana", "ana-password").await
    }

    /// `RECORDS` contacts; answers their ids.
    async fn contacts(&self, cookie: &str) -> Vec<i64> {
        let mut ids = Vec::with_capacity(RECORDS);
        for index in 0..RECORDS {
            let (_, created, _) = self
                .call(
                    "POST",
                    "/api/v1/models/res.partner/create",
                    Some(cookie),
                    json!({ "values": { "name": format!("Contact {index:03}"), "email": format!("contact{index}@example.com"), "city": "Lima" } }),
                )
                .await;
            ids.push(created["id"].as_i64().expect("contact id"));
        }
        ids
    }
}

#[tokio::test]
async fn logging_in_and_reading_the_session_cost_a_few_statements() {
    let server = TestServer::start("api_budget_session").await;
    let login = server
        .measured(
            "POST",
            "/api/v1/session/login",
            None,
            json!({ "login": "admin", "password": "admin-password" }),
        )
        .await;
    QueryBudget::constant(22).assert_within("login", 1, login);
    let admin = server.login("admin", "admin-password").await;
    let ana = server.internal_user(&admin).await;
    let session = server
        .measured("GET", "/api/v1/session", Some(&ana), json!(null))
        .await;
    QueryBudget::constant(7).assert_within("GET /session", 1, session);
}

#[tokio::test]
async fn the_list_and_the_form_cost_the_same_for_any_page() {
    let server = TestServer::start("api_budget_list").await;
    let admin = server.login("admin", "admin-password").await;
    let ana = server.internal_user(&admin).await;
    let ids = server.contacts(&ana).await;
    let list = server
        .measured(
            "POST",
            "/api/v1/models/res.partner/search_read",
            Some(&ana),
            json!({
                "domain": [],
                "fields": ["complete_name", "email", "phone", "city", "state_id", "country_id", "category_id", "company_id"],
                "limit": 80,
            }),
        )
        .await;
    QueryBudget::constant(10).assert_within("list of 80 contacts", 80, list);
    let grouping = json!({ "domain": [], "groupby": "country_id", "aggregates": [] });
    let first_grouping = server
        .measured(
            "POST",
            "/api/v1/models/res.partner/read_group",
            Some(&ana),
            grouping.clone(),
        )
        .await;
    let grouped = server
        .measured(
            "POST",
            "/api/v1/models/res.partner/read_group",
            Some(&ana),
            grouping,
        )
        .await;
    assert!(
        grouped < first_grouping,
        "field labels are read once: {first_grouping} statements, then {grouped}"
    );
    QueryBudget::constant(3).assert_within("grouping contacts", 1, grouped);
    let (_, limited, _) = server
        .call(
            "POST",
            "/api/v1/models/res.partner/search_read",
            Some(&ana),
            json!({ "domain": [["city", "=", "Lima"]], "fields": ["name"], "limit": 10, "count_limit": 50 }),
        )
        .await;
    assert_eq!(
        (limited["total"].clone(), limited["total_limited"].clone()),
        (json!(50), json!(true)),
        "the count stops at count_limit"
    );
    let (_, exact, _) = server
        .call(
            "POST",
            "/api/v1/models/res.partner/search_read",
            Some(&ana),
            json!({ "domain": [["city", "=", "Lima"]], "fields": ["name"], "limit": 10, "count_limit": RECORDS }),
        )
        .await;
    assert_eq!(
        (exact["total"].clone(), exact["total_limited"].clone()),
        (json!(RECORDS), json!(false)),
        "as many records as the limit are not more than it"
    );
    let form = server
        .measured(
            "POST",
            "/api/v1/models/res.partner/read",
            Some(&ana),
            json!({
                "ids": [ids[0]],
                "fields": ["name", "email", "phone", "parent_id", "type", "street", "city", "state_id", "zip", "country_id", "vat", "lang", "category_id", "child_ids", "company_id"],
            }),
        )
        .await;
    QueryBudget::constant(6).assert_within("form of a contact", 1, form);
}

#[tokio::test]
async fn writing_many_records_with_their_audit_is_set_based() {
    let server = TestServer::start("api_budget_write").await;
    let admin = server.login("admin", "admin-password").await;
    let ana = server.internal_user(&admin).await;
    let ids = server.contacts(&ana).await;
    let written = server
        .measured(
            "POST",
            "/api/v1/models/res.partner/write",
            Some(&ana),
            json!({ "ids": ids, "values": { "email": "changed@example.com", "phone": "+51 999 000 111" } }),
        )
        .await;
    QueryBudget::constant(9).assert_within("POST /write with audit", RECORDS as u64, written);
}
