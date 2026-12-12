use chrono::NaiveDate;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PermissionCacheKey {
    pub user_id: i64,
    pub company_id: i64,
    pub company_ids: Vec<i64>,
    pub today: NaiveDate,
    pub language: String,
    pub model: String,
}
