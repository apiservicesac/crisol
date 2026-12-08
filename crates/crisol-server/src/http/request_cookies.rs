use std::collections::HashMap;

use axum::http::{HeaderMap, header};

use super::SessionCookie;

/// The cookies of a request but the session's, by name: what modules may
/// read (a trusted browser's `td_id`).
pub(crate) struct RequestCookies;

impl RequestCookies {
    pub(crate) fn of(headers: &HeaderMap) -> HashMap<String, String> {
        headers
            .get_all(header::COOKIE)
            .iter()
            .filter_map(|value| value.to_str().ok())
            .flat_map(|value| value.split(';'))
            .filter_map(|pair| pair.trim().split_once('='))
            .filter(|(name, _)| *name != SessionCookie::NAME)
            .map(|(name, value)| (name.to_owned(), value.to_owned()))
            .collect()
    }
}
