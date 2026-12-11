use chrono::NaiveDate;
use serde_json::{Value as Json, json};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionSubject {
    pub user_id: i64,
    pub partner_id: Option<i64>,
    pub company_id: i64,
    pub company_ids: Vec<i64>,
    pub group_ids: Vec<i64>,
    pub language: String,
    pub today: NaiveDate,
    pub generation: i64,
}

impl PermissionSubject {
    pub fn placeholder(&self, name: &str) -> Option<Json> {
        Some(match name {
            "user_id" => json!(self.user_id),
            "partner_id" => self.partner_id.map_or(Json::Bool(false), Json::from),
            "company_id" => json!(self.company_id),
            "company_ids" => json!(self.company_ids),
            "group_ids" => json!(self.group_ids),
            "today" => json!(self.today.to_string()),
            _ => return None,
        })
    }

    pub(crate) fn cache_key(&self, model: &str) -> String {
        format!(
            "{}|{}|{}|{:?}|{}|{}|{model}",
            self.generation,
            self.user_id,
            self.company_id,
            self.company_ids,
            self.today,
            self.language
        )
    }
}
