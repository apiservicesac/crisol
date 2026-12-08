use axum::http::HeaderValue;
use crisol_orm::RouteCookie;

/// The `Set-Cookie` of a cookie a module route asks for, with the same
/// attributes as the session cookie.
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
