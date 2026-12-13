use axum::http::HeaderValue;
use crisol_hooks::RouteCookie;

pub(crate) struct ResponseCookie;

impl ResponseCookie {
    pub(crate) fn header(cookie: &RouteCookie, secure: bool) -> HeaderValue {
        let secure = if secure { "; Secure" } else { "" };
        let value = format!(
            "{}={}; Path=/; HttpOnly; SameSite=Lax; Max-Age={}{secure}",
            cookie.name, cookie.value, cookie.max_age_seconds
        );
        HeaderValue::from_str(&value).unwrap_or_else(|_| HeaderValue::from_static(""))
    }
}
