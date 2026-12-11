use axum::extract::Request;
use axum::http::{HeaderMap, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::{ApiError, ForwardedHeaders};

/// Defense against cross-site request forgery beyond `SameSite=Lax`
/// cookies: requests that change something (any method but GET, HEAD and
/// OPTIONS, and the GETs that print reports) must come from the web
/// client's own origin. Browsers say where a request comes from with
/// `Sec-Fetch-Site`; a `cross-site` or `same-site` one (a sibling
/// subdomain) is refused. Older browsers send `Origin` instead, which
/// must name the host the request was sent to. Programs, which send
/// neither, are not browsers and carry no ambient cookie.
pub(crate) struct CrossSiteGuard;

impl CrossSiteGuard {
    pub(crate) const FETCH_SITE: &'static str = "sec-fetch-site";
    pub(crate) const ALLOWED_SITES: [&'static str; 2] = ["same-origin", "none"];
    /// GET endpoints (under `/api/v1`) that create something: print jobs
    /// and report attachments.
    pub(crate) const GUARDED_GET_PREFIX: &'static str = "/report/";

    pub(crate) async fn check(request: Request, next: Next) -> Response {
        if Self::guarded(request.method(), request.uri().path())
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

    fn guarded(method: &Method, path: &str) -> bool {
        match *method {
            Method::GET => path.starts_with(Self::GUARDED_GET_PREFIX),
            Method::HEAD | Method::OPTIONS => false,
            _ => true,
        }
    }

    fn same_origin(headers: &HeaderMap) -> bool {
        let text = |name: &str| headers.get(name).and_then(|value| value.to_str().ok());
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
