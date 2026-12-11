use axum::Router;
use axum::http::{HeaderName, HeaderValue, header};
use tower_http::set_header::SetResponseHeaderLayer;

/// The headers every answer carries unless it sets its own (files keep
/// their sandbox policy): a Content-Security-Policy fit for the web client
/// (its own scripts only, inline styles, images from data and blob URLs,
/// never framed), no MIME sniffing, the referrer kept to this origin, no
/// powerful browser features, and HSTS behind HTTPS.
pub(crate) struct SecurityHeaders;

impl SecurityHeaders {
    pub(crate) const CONTENT_SECURITY_POLICY: &'static str = "default-src 'self'; script-src 'self'; \
        style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; \
        connect-src 'self'; frame-src 'self' blob: data:; worker-src 'self' blob:; \
        object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'";
    pub(crate) const FRAME_OPTIONS: &'static str = "DENY";
    pub(crate) const NO_SNIFF: &'static str = "nosniff";
    pub(crate) const REFERRER_POLICY: &'static str = "same-origin";
    pub(crate) const PERMISSIONS_POLICY: &'static str =
        "camera=(), microphone=(), geolocation=(), payment=()";
    pub(crate) const STRICT_TRANSPORT_SECURITY: &'static str =
        "max-age=31536000; includeSubDomains";

    /// `secure`: the server is reached over HTTPS (`Secure` cookies).
    pub(crate) fn apply(router: Router, secure: bool) -> Router {
        let mut router = router
            .layer(Self::header(
                header::CONTENT_SECURITY_POLICY,
                Self::CONTENT_SECURITY_POLICY,
            ))
            .layer(Self::header(header::X_FRAME_OPTIONS, Self::FRAME_OPTIONS))
            .layer(Self::header(header::X_CONTENT_TYPE_OPTIONS, Self::NO_SNIFF))
            .layer(Self::header(header::REFERRER_POLICY, Self::REFERRER_POLICY))
            .layer(Self::header(
                HeaderName::from_static("permissions-policy"),
                Self::PERMISSIONS_POLICY,
            ));
        if secure {
            router = router.layer(Self::header(
                header::STRICT_TRANSPORT_SECURITY,
                Self::STRICT_TRANSPORT_SECURITY,
            ));
        }
        router
    }

    fn header(name: HeaderName, value: &'static str) -> SetResponseHeaderLayer<HeaderValue> {
        SetResponseHeaderLayer::if_not_present(name, HeaderValue::from_static(value))
    }
}
