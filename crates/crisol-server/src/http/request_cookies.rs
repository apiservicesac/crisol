use std::collections::HashMap;

use axum::http::{HeaderMap, header};

use super::SessionCookie;
use crate::RequestHeaders;

pub(crate) struct RequestCookies;

impl RequestCookies {
    pub(crate) fn of(headers: &HeaderMap) -> HashMap<String, String> {
        RequestHeaders::texts(headers, header::COOKIE)
            .flat_map(|value| value.split(';'))
            .filter_map(|pair| pair.trim().split_once('='))
            .filter(|(name, _)| *name != SessionCookie::NAME)
            .map(|(name, value)| (name.to_owned(), value.to_owned()))
            .collect()
    }
}
