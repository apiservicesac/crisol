use std::path::Path;

use axum::Router;
use axum::body::Body;
use axum::extract::Request;
use axum::http::{HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use tower::ServiceExt;
use tower_http::services::{ServeDir, ServeFile};

use super::AssetPath;

/// Serves the built web client: its files, and its page for every screen
/// path. Files named after their content are kept a year by browsers; the
/// page is checked on every visit, so a new build is picked up at once and
/// never mixed with an old one.
pub struct WebClient;

impl WebClient {
    pub const CACHE_FINGERPRINTED: &'static str = "public, max-age=31536000, immutable";
    pub const CACHE_REVALIDATE: &'static str = "no-cache";
    pub const PAGE: &'static str = "index.html";

    pub fn router(directory: &Path) -> Router {
        let page = directory.join(Self::PAGE);
        let screens = move |request: Request| {
            let page = page.clone();
            async move { Self::screen_or_missing(page.as_path(), request).await }
        };
        Router::new()
            .fallback_service(ServeDir::new(directory).fallback(axum::routing::any(screens)))
            .layer(middleware::from_fn(Self::cache_headers))
    }

    /// A screen path answers the client's page; a missing file is not found,
    /// so a page left open across a new build learns its files are gone
    /// instead of running the page as a script.
    async fn screen_or_missing(page: &Path, request: Request) -> Response {
        if AssetPath::new(request.uri().path()).names_file() {
            return StatusCode::NOT_FOUND.into_response();
        }
        match ServeFile::new(page).oneshot(request).await {
            Ok(response) => response.map(Body::new),
            Err(error) => match error {},
        }
    }

    async fn cache_headers(request: Request, next: Next) -> Response {
        let fingerprinted = AssetPath::new(request.uri().path()).is_fingerprinted();
        let mut response = next.run(request).await;
        if response.status().is_success() {
            let policy = if fingerprinted {
                Self::CACHE_FINGERPRINTED
            } else {
                Self::CACHE_REVALIDATE
            };
            response
                .headers_mut()
                .insert(header::CACHE_CONTROL, HeaderValue::from_static(policy));
        }
        response
    }
}
