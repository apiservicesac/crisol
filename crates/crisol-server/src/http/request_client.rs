use axum::http::{HeaderMap, header};
use crisol_security::ClientDescription;

use crate::ForwardedHeaders;

/// The device behind a request, from its headers: its address (which
/// `ForwardedHeaders` left in `X-Forwarded-For` or `X-Real-IP`) and the
/// `User-Agent`.
pub(crate) struct RequestClient;

impl RequestClient {
    pub(crate) fn describe(headers: &HeaderMap) -> ClientDescription {
        let header_text = |name: &str| {
            headers
                .get(name)
                .and_then(|value| value.to_str().ok())
                .map(str::trim)
                .filter(|value| !value.is_empty())
        };
        let ip_address = header_text(ForwardedHeaders::FORWARDED_FOR)
            .and_then(|addresses| addresses.split(',').next())
            .map(str::trim)
            .or_else(|| header_text(ForwardedHeaders::REAL_IP))
            .map(str::to_owned);
        let user_agent = headers
            .get(header::USER_AGENT)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default();
        ClientDescription::new(ip_address, user_agent)
    }
}
