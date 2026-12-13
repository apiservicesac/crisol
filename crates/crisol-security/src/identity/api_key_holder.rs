use chrono::{DateTime, Utc};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiKeyHolder {
    pub user_id: i64,
    pub scope: Option<String>,
    pub expires_at: Option<DateTime<Utc>>,
}
