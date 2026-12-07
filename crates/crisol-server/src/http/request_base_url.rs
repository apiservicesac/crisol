use axum::http::HeaderMap;

use super::ForwardedHeaders;

/// The address a request reached the server at, `scheme://host`, through
/// a trusted reverse proxy's headers.
pub(crate) struct RequestBaseUrl;

impl RequestBaseUrl {
    pub(crate) fn of(headers: &HeaderMap) -> Option<String> {
        let header = |name: &str| {
            headers
                .get(name)
                .and_then(|value| value.to_str().ok())
                .map(|value| {
                    value
                        .split(',')
                        .next()
                        .unwrap_or_default()
                        .trim()
                        .to_owned()
                })
                .filter(|value| !value.is_empty())
        };
        let host = header(ForwardedHeaders::FORWARDED_HOST).or_else(|| header("host"))?;
        let scheme =
            header(ForwardedHeaders::FORWARDED_PROTOCOL).unwrap_or_else(|| "http".to_owned());
        Some(format!("{scheme}://{host}"))
    }
}
