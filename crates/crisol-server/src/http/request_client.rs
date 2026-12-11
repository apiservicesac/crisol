use axum::http::{HeaderMap, header};
use crisol_security::ClientDescription;

use crate::ForwardedHeaders;
use crate::RequestHeaders;

pub(crate) struct RequestClient;

impl RequestClient {
    pub(crate) fn describe(headers: &HeaderMap) -> ClientDescription {
        let header_text = |name: &str| {
            RequestHeaders::text(headers, name)
                .map(str::trim)
                .filter(|value| !value.is_empty())
        };
        let ip_address = header_text(ForwardedHeaders::FORWARDED_FOR)
            .and_then(|addresses| addresses.split(',').next())
            .map(str::trim)
            .or_else(|| header_text(ForwardedHeaders::REAL_IP))
            .map(str::to_owned);
        let user_agent = RequestHeaders::text(headers, header::USER_AGENT).unwrap_or_default();
        ClientDescription::new(ip_address, user_agent)
    }
}
