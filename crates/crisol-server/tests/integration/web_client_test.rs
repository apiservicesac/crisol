use std::path::PathBuf;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use axum::response::Response;
use crisol_server::WebClient;
use http_body_util::BodyExt;
use tower::ServiceExt;
use tower_http::compression::CompressionLayer;

/// A built web client in its own folder: the page, a script named after its
/// content, and a font under `media/`.
struct BuiltClient {
    directory: PathBuf,
}

impl BuiltClient {
    const SCRIPT: &'static str = "main-ABCD1234.js";

    fn new(name: &str) -> Self {
        let directory = std::env::temp_dir().join(format!("crisol_web_client_{name}"));
        std::fs::create_dir_all(directory.join("media")).unwrap();
        std::fs::write(
            directory.join("index.html"),
            "<!doctype html><title>Crisol</title>",
        )
        .unwrap();
        std::fs::write(
            directory.join(Self::SCRIPT),
            "console.log('crisol');\n".repeat(200),
        )
        .unwrap();
        std::fs::write(directory.join("media/font-WXYZ5678.woff2"), [0_u8; 64]).unwrap();
        Self { directory }
    }

    fn router(&self) -> Router {
        WebClient::router(&self.directory).layer(CompressionLayer::new())
    }

    async fn get(&self, path: &str, encoding: Option<&str>) -> Response {
        let mut request = Request::builder().uri(path);
        if let Some(encoding) = encoding {
            request = request.header(header::ACCEPT_ENCODING, encoding);
        }
        self.router()
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap()
    }
}

impl Drop for BuiltClient {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

#[tokio::test]
async fn files_named_after_their_content_are_kept_a_year() {
    let client = BuiltClient::new("fingerprinted");
    for path in ["/main-ABCD1234.js", "/media/font-WXYZ5678.woff2"] {
        let response = client.get(path, None).await;
        assert_eq!(response.status(), StatusCode::OK, "{path}");
        assert_eq!(
            response.headers()[header::CACHE_CONTROL],
            WebClient::CACHE_FINGERPRINTED,
            "{path}"
        );
    }
}

#[tokio::test]
async fn the_page_is_checked_on_every_visit() {
    let client = BuiltClient::new("page");
    for path in ["/", "/crisol/contacts/7", "/login"] {
        let response = client.get(path, None).await;
        assert_eq!(response.status(), StatusCode::OK, "{path}");
        assert_eq!(
            response.headers()[header::CACHE_CONTROL],
            WebClient::CACHE_REVALIDATE,
            "{path}"
        );
        let body = response.into_body().collect().await.unwrap().to_bytes();
        assert!(
            String::from_utf8_lossy(&body).contains("<title>Crisol</title>"),
            "{path}"
        );
    }
}

#[tokio::test]
async fn a_missing_file_is_not_found_instead_of_the_page() {
    let client = BuiltClient::new("missing");
    let response = client.get("/chunk-GONE0000.js", None).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert!(response.headers().get(header::CACHE_CONTROL).is_none());
}

#[tokio::test]
async fn scripts_travel_compressed_when_the_browser_accepts_it() {
    let client = BuiltClient::new("compressed");
    let response = client
        .get(&format!("/{}", BuiltClient::SCRIPT), Some("gzip"))
        .await;
    assert_eq!(response.headers()[header::CONTENT_ENCODING], "gzip");
    let body = response.into_body().collect().await.unwrap().to_bytes();
    assert!(body.len() < 4_600 / 4, "{} bytes", body.len());
}
