/// A cookie a route asks the server to set; the server adds `Path=/`,
/// `HttpOnly`, `SameSite=Lax` and `Secure` behind HTTPS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteCookie {
    pub name: String,
    pub value: String,
    pub max_age_seconds: i64,
}
