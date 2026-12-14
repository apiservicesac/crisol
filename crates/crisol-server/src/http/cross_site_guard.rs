use axum::extract::Request;
use axum::http::{HeaderMap, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::{ApiError, ForwardedHeaders, RequestHeaders};

// CSRF defence beyond SameSite=Lax, WebSocket handshakes included; requests with neither Sec-Fetch-Site nor Origin are not browsers.
pub(crate) struct CrossSiteGuard;

impl CrossSiteGuard {
    pub(crate) const FETCH_SITE: &'static str = "sec-fetch-site";
    pub(crate) const ALLOWED_SITES: [&'static str; 2] = ["same-origin", "none"];
    const WEBSOCKET: &'static str = "websocket";

    pub(crate) async fn check(request: Request, next: Next) -> Response {
        if Self::guarded(request.method(), request.headers())
            && !Self::same_origin(request.headers())
        {
            return ApiError::new(
                StatusCode::FORBIDDEN,
                "cross_site_request",
                "Requests from another site are refused",
            )
            .into_response();
        }
        next.run(request).await
    }

    fn guarded(method: &Method, headers: &HeaderMap) -> bool {
        let upgrade = RequestHeaders::text(headers, header::UPGRADE.as_str())
            .is_some_and(|upgrade| upgrade.eq_ignore_ascii_case(Self::WEBSOCKET));
        upgrade || !matches!(*method, Method::GET | Method::HEAD | Method::OPTIONS)
    }

    fn same_origin(headers: &HeaderMap) -> bool {
        let text = |name: &str| RequestHeaders::text(headers, name);
        if let Some(site) = text(Self::FETCH_SITE) {
            return Self::ALLOWED_SITES.contains(&site.trim());
        }
        let Some(origin) = text(header::ORIGIN.as_str()) else {
            return true;
        };
        let origin_host = origin
            .split_once("://")
            .map_or(origin, |(_, rest)| rest)
            .trim_end_matches('/');
        [
            text(header::HOST.as_str()),
            text(ForwardedHeaders::FORWARDED_HOST),
        ]
        .into_iter()
        .flatten()
        .any(|host| host.trim().eq_ignore_ascii_case(origin_host))
    }
}
