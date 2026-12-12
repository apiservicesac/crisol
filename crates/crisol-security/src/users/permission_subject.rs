use std::sync::Arc;

use chrono::NaiveDate;
use serde_json::{Value as Json, json};

use crate::{PermissionCacheKey, UserContext};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionSubject {
    pub user: Arc<UserContext>,
    pub partner_id: Option<i64>,
    pub today: NaiveDate,
    pub generation: i64,
}

impl PermissionSubject {
    pub fn placeholder(&self, name: &str) -> Option<Json> {
        Some(match name {
            "user_id" => json!(self.user.user_id),
            "partner_id" => self.partner_id.map_or(Json::Bool(false), Json::from),
            "company_id" => json!(self.user.company_id),
            "company_ids" => json!(self.user.company_ids),
            "group_ids" => json!(self.user.group_ids),
            "today" => json!(self.today.to_string()),
            _ => return None,
        })
    }

    pub(crate) fn cache_key(&self, model: &str) -> PermissionCacheKey {
        PermissionCacheKey {
            user_id: self.user.user_id,
            company_id: self.user.company_id,
            company_ids: self.user.company_ids.clone(),
            today: self.today,
            language: self.user.language.clone(),
            model: model.to_owned(),
        }
    }
}
