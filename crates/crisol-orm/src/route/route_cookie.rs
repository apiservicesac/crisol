#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteCookie {
    pub name: String,
    pub value: String,
    pub max_age_seconds: i64,
}
