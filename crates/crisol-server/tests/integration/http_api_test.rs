use std::net::SocketAddr;

use crate::support::TestServer;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode, header};
use crisol_core::Domain;
use crisol_orm::SearchOptions;
use serde_json::{Value, json};
use tower::ServiceExt;

#[tokio::test]
async fn answers_carry_the_security_headers() {
    let server = TestServer::start("api_security_headers").await;
    let response = server
        .router
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/session")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let headers = response.headers();
    let policy = headers[header::CONTENT_SECURITY_POLICY].to_str().unwrap();
    assert!(policy.contains("frame-ancestors 'none'") && policy.contains("script-src 'self'"));
    assert_eq!(headers[header::X_FRAME_OPTIONS], "DENY");
    assert_eq!(headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    assert_eq!(headers[header::REFERRER_POLICY], "same-origin");
    assert!(
        headers.get(header::STRICT_TRANSPORT_SECURITY).is_none(),
        "no HSTS over plain HTTP"
    );
}

#[tokio::test]
async fn changes_from_another_site_are_refused() {
    let server = TestServer::start("api_cross_site").await;
    let cookie = server.login("admin", "admin-password").await;
    let send = |method: &str, path: &str, name: &str, value: &str| {
        Request::builder()
            .method(method)
            .uri(path)
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::COOKIE, cookie.as_str())
            .header(header::HOST, "erp.example.com")
            .header(name, value)
            .body(Body::from(
                json!({ "values": { "name": "Forged" } }).to_string(),
            ))
            .unwrap()
    };
    let create = "/api/v1/models/res.partner/create";
    for (name, value, expected) in [
        ("sec-fetch-site", "cross-site", StatusCode::FORBIDDEN),
        ("sec-fetch-site", "same-site", StatusCode::FORBIDDEN),
        ("origin", "https://evil.example.com", StatusCode::FORBIDDEN),
        ("sec-fetch-site", "same-origin", StatusCode::OK),
        ("origin", "https://erp.example.com", StatusCode::OK),
    ] {
        let response = server
            .router
            .clone()
            .oneshot(send("POST", create, name, value))
            .await
            .unwrap();
        assert_eq!(response.status(), expected, "{name}: {value}");
    }
    let report = server
        .router
        .clone()
        .oneshot(send(
            "POST",
            "/api/v1/reports/print",
            "sec-fetch-site",
            "cross-site",
        ))
        .await
        .unwrap();
    assert_eq!(
        report.status(),
        StatusCode::FORBIDDEN,
        "printing creates jobs"
    );
    let read = server
        .router
        .clone()
        .oneshot(send(
            "GET",
            "/api/v1/session",
            "sec-fetch-site",
            "cross-site",
        ))
        .await
        .unwrap();
    assert_eq!(
        read.status(),
        StatusCode::OK,
        "reads are left to SameSite and CORS"
    );
}

#[tokio::test]
async fn forwarded_addresses_are_only_believed_from_trusted_proxies() {
    let server = TestServer::start("api_forwarded_headers").await;
    let login = |peer: [u8; 4], forwarded_for: &str| {
        Request::builder()
            .method("POST")
            .uri("/api/v1/session/login")
            .header(header::CONTENT_TYPE, "application/json")
            .header("x-forwarded-for", forwarded_for)
            .header("x-real-ip", "10.9.9.9")
            .extension(ConnectInfo(SocketAddr::from((peer, 40000))))
            .body(Body::from(
                json!({"login": "admin", "password": "admin-password"}).to_string(),
            ))
            .unwrap()
    };
    for (peer, forwarded_for) in [
        ([203, 0, 113, 7], "10.9.9.9"),
        ([127, 0, 0, 1], "10.9.9.9, 198.51.100.1, 127.0.0.1"),
    ] {
        let response = server
            .router
            .clone()
            .oneshot(login(peer, forwarded_for))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }
    let mut environment = server.database.environment().await;
    let mut addresses: Vec<String> = environment
        .search_read(
            "res.device",
            &Domain::all(),
            &["ip_address"],
            &SearchOptions::new(),
        )
        .await
        .unwrap()
        .iter()
        .filter_map(|row| row.get("ip_address").and_then(crisol_core::Value::as_text))
        .map(str::to_owned)
        .collect();
    addresses.sort();
    assert_eq!(
        addresses,
        vec!["198.51.100.1".to_owned(), "203.0.113.7".to_owned()],
        "an untrusted peer is itself the client; a trusted proxy names the client it saw"
    );
}

#[tokio::test]
async fn the_openapi_document_is_served_without_a_session() {
    let server = TestServer::start("api_openapi").await;
    let (status, document, _) = server
        .call("GET", "/api/openapi.json", None, Value::Null)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(document["openapi"], "3.1.0");
    let models = &document["paths"]["/api/v1/models/{model}/read"]["post"]["parameters"][0]["schema"]
        ["enum"];
    assert!(
        models
            .as_array()
            .unwrap()
            .contains(&Value::from("res.partner")),
        "the installed models are listed: {models}"
    );
}

#[tokio::test]
async fn answers_tell_their_duration_and_statements() {
    let server = TestServer::start("api_server_timing").await;
    let cookie = server.login("admin", "admin-password").await;
    for path in ["/api/v1/models/res.partner/fields", "/api/v1/navigation"] {
        let answer = server
            .client
            .exchange("GET", path, Some(&cookie), json!(null), &[])
            .await;
        assert_eq!(answer.status, StatusCode::OK, "{path}");
        let timing = answer.headers["server-timing"].to_str().unwrap();
        assert!(timing.starts_with("app;dur="), "{path}: {timing}");
        let statements = timing
            .split("sql;desc=\"")
            .nth(1)
            .and_then(|rest| rest.split(' ').next())
            .and_then(|count| count.parse::<u64>().ok());
        assert!(
            statements.is_some_and(|count| count > 0),
            "{path}: {timing}"
        );
    }
}
