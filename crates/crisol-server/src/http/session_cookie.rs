use axum::http::{HeaderMap, HeaderValue, header};
use crisol_security::{Authenticator, SessionToken};

/// The `crisol_session` cookie.
pub(crate) struct SessionCookie;

impl SessionCookie {
    pub(crate) const NAME: &'static str = "crisol_session";

    pub(crate) fn read(headers: &HeaderMap) -> Option<SessionToken> {
        headers
            .get_all(header::COOKIE)
            .iter()
            .filter_map(|value| value.to_str().ok())
            .flat_map(|value| value.split(';'))
            .filter_map(|pair| pair.trim().split_once('='))
            .find(|(name, _)| *name == Self::NAME)
            .map(|(_, value)| SessionToken::from_value(value))
    }

    pub(crate) fn set(token: &SessionToken, secure: bool) -> HeaderValue {
        let max_age = Authenticator::SESSION_DAYS * 24 * 3600;
        let secure = if secure { "; Secure" } else { "" };
        let cookie = format!(
            "{}={}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}{secure}",
            Self::NAME,
            token.value()
        );
        HeaderValue::from_str(&cookie).unwrap_or_else(|_| HeaderValue::from_static(""))
    }

    pub(crate) fn clear() -> HeaderValue {
        HeaderValue::from_static("crisol_session=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0")
    }
}
