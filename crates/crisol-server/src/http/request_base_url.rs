use axum::http::HeaderMap;

use super::ForwardedHeaders;
use crate::RequestHeaders;

pub(crate) struct RequestBaseUrl;

impl RequestBaseUrl {
    pub(crate) fn of(headers: &HeaderMap) -> Option<String> {
        let header = |name: &str| {
            RequestHeaders::text(headers, name)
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
