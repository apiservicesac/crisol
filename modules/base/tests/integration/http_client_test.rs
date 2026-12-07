use std::time::Duration;

use crisol_module_base::services::{ChunkedBody, HttpClient, HttpRequest};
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
                    .find_map(|line| line.strip_prefix("Content-Length: "))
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

#[tokio::test]
async fn a_json_request_gets_its_answer() {
    let (base, server) =
        serve_once(b"HTTP/1.1 201 Created\r\nContent-Length: 11\r\n\r\n{\"id\": 42}\n").await;
    let request = HttpRequest::new("post", &format!("{base}/messages?unit=1"))
        .header("Authorization", "Bearer secret")
        .json(&serde_json::json!({"to": "+51987654321"}));
    let response = HttpClient::send(&request).await.unwrap();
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
    let response = HttpClient::send(&HttpRequest::new("GET", &base))
        .await
        .unwrap();
    assert_eq!(response.status, 503);
    assert!(response.is_temporary_failure());
    assert_eq!(response.text(), "busy, wait");
    assert_eq!(
        ChunkedBody::decode(b"3;name=x\r\nabc\r\n0\r\n\r\n").unwrap(),
        b"abc"
    );
}

#[tokio::test]
async fn wrong_urls_headers_and_dead_servers_fail() {
    let unsupported = HttpClient::send(&HttpRequest::new("GET", "ftp://example.com/"))
        .await
        .unwrap_err();
    assert!(!unsupported.temporary);
    let injected = HttpClient::send(
        &HttpRequest::new("GET", "http://127.0.0.1:9/").header("X-Name", "a\r\nHost: evil"),
    )
    .await
    .unwrap_err();
    assert!(injected.reason.contains("invalid header"));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    drop(listener);
    let refused = HttpClient::send(&HttpRequest::new("GET", &format!("http://{address}/")))
        .await
        .unwrap_err();
    assert!(refused.temporary, "{}", refused.reason);
    let silent = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let silent_address = silent.local_addr().unwrap();
    let timed_out = HttpClient::send_within(
        &HttpRequest::new("GET", &format!("http://{silent_address}/")),
        Duration::from_millis(200),
    )
    .await
    .unwrap_err();
    assert!(timed_out.temporary);
    drop(silent);
}
