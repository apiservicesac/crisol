use std::time::Duration;

use crisol_module_base::services::{EgressPolicy, HttpClient, HttpRequest};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// A one-shot HTTP server on a local port: answers `answer` to the first
/// request and hands back what it received.
async fn serve_once(answer: &'static [u8]) -> (String, tokio::task::JoinHandle<Vec<u8>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let handle = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut received = Vec::new();
        let mut buffer = [0u8; 4096];
        loop {
            let read = socket.read(&mut buffer).await.unwrap();
            received.extend_from_slice(&buffer[..read]);
            let text = String::from_utf8_lossy(&received).to_string();
            if let Some(end) = text.find("\r\n\r\n") {
                let length: usize = text
                    .lines()
                    .find_map(|line| {
                        line.to_ascii_lowercase()
                            .strip_prefix("content-length: ")
                            .map(str::to_owned)
                    })
                    .and_then(|length| length.trim().parse().ok())
                    .unwrap_or(0);
                if received.len() >= end + 4 + length {
                    break;
                }
            }
            if read == 0 {
                break;
            }
        }
        socket.write_all(answer).await.unwrap();
        socket.shutdown().await.unwrap();
        received
    });
    (format!("http://{address}"), handle)
}

/// A request to the local test servers, which the default policy refuses.
async fn local(
    request: &HttpRequest,
) -> Result<crisol_module_base::services::HttpResponse, crisol_module_base::services::HttpFailure> {
    HttpClient::send_with(request, HttpClient::TIMEOUT, EgressPolicy::ANY).await
}

#[tokio::test]
async fn a_json_request_gets_its_answer() {
    let (base, server) =
        serve_once(b"HTTP/1.1 201 Created\r\nContent-Length: 11\r\n\r\n{\"id\": 42}\n").await;
    let request = HttpRequest::new("post", &format!("{base}/messages?unit=1"))
        .header("Authorization", "Bearer secret")
        .json(&serde_json::json!({"to": "+51987654321"}));
    let response = local(&request).await.unwrap();
    assert_eq!(response.status, 201);
    assert!(response.is_success());
    assert_eq!(response.json(), Some(serde_json::json!({"id": 42})));
    let received = String::from_utf8(server.await.unwrap()).unwrap();
    assert!(received.starts_with("POST /messages?unit=1 HTTP/1.1\r\n"));
    assert!(received.contains("Authorization: Bearer secret\r\n"));
    assert!(received.contains("Content-Type: application/json\r\n"));
    assert!(received.ends_with("{\"to\":\"+51987654321\"}"));
}

#[tokio::test]
async fn chunked_answers_are_joined() {
    let (base, _server) = serve_once(
        b"HTTP/1.1 503 Service Unavailable\r\nTransfer-Encoding: chunked\r\n\r\n4\r\nbusy\r\n6\r\n, wait\r\n0\r\n\r\n",
    )
    .await;
    let response = local(&HttpRequest::new("GET", &base)).await.unwrap();
    assert_eq!(response.status, 503);
    assert!(response.is_temporary_failure());
    assert_eq!(response.text(), "busy, wait");
}

#[tokio::test]
async fn wrong_urls_headers_and_dead_servers_fail() {
    let unsupported = local(&HttpRequest::new("GET", "ftp://example.com/"))
        .await
        .unwrap_err();
    assert!(!unsupported.temporary);
    let injected =
        local(&HttpRequest::new("GET", "http://127.0.0.1:9/").header("X-Name", "a\r\nHost: evil"))
            .await
            .unwrap_err();
    assert!(injected.reason.contains("invalid header"));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    drop(listener);
    let refused = local(&HttpRequest::new("GET", &format!("http://{address}/")))
        .await
        .unwrap_err();
    assert!(refused.temporary, "{}", refused.reason);
    let silent = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let silent_address = silent.local_addr().unwrap();
    let timed_out = HttpClient::send_with(
        &HttpRequest::new("GET", &format!("http://{silent_address}/")),
        Duration::from_millis(200),
        EgressPolicy::ANY,
    )
    .await
    .unwrap_err();
    assert!(timed_out.temporary);
    drop(silent);
}

#[tokio::test]
async fn redirects_are_not_followed_and_answers_are_bounded() {
    let (base, _server) = serve_once(
        b"HTTP/1.1 302 Found\r\nLocation: http://169.254.169.254/latest\r\nContent-Length: 0\r\n\r\n",
    )
    .await;
    let response = local(&HttpRequest::new("GET", &base)).await.unwrap();
    assert_eq!(response.status, 302, "the redirect is the answer");
    let huge: &'static [u8] = Box::leak(
        format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {length}\r\n\r\n{body}",
            length = HttpClient::MAX_RESPONSE_BYTES + 1,
            body = "x".repeat(HttpClient::MAX_RESPONSE_BYTES + 1)
        )
        .into_bytes()
        .into_boxed_slice(),
    );
    let (base, _server) = serve_once(huge).await;
    let too_large = local(&HttpRequest::new("GET", &base)).await.unwrap_err();
    assert!(
        too_large.reason.contains("too large"),
        "{}",
        too_large.reason
    );
}

#[tokio::test]
async fn private_and_local_addresses_are_refused_by_default() {
    let (base, _server) = serve_once(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n").await;
    for url in [
        base.clone(),
        "http://localhost:9222/json/new".to_owned(),
        "http://169.254.169.254/latest/meta-data".to_owned(),
        "http://10.0.0.5/".to_owned(),
        "http://[::1]:5432/".to_owned(),
        "http://[::ffff:127.0.0.1]/".to_owned(),
    ] {
        let refused = HttpClient::send_with(
            &HttpRequest::new("GET", &url),
            HttpClient::TIMEOUT,
            EgressPolicy::PUBLIC_ONLY,
        )
        .await
        .unwrap_err();
        assert!(
            !refused.temporary && refused.reason.contains("private or local"),
            "{url}: {}",
            refused.reason
        );
    }
    for (address, public) in [
        ("8.8.8.8", true),
        ("2606:4700:4700::1111", true),
        ("192.168.1.10", false),
        ("100.64.0.1", false),
        ("fd00::1", false),
        ("fe80::1", false),
    ] {
        assert_eq!(
            EgressPolicy::is_public(address.parse().unwrap()),
            public,
            "{address}"
        );
    }
    let smtp = EgressPolicy::PUBLIC_ONLY.resolve("localhost", 25).await;
    assert!(smtp.is_err(), "mail servers follow the same policy");
}
