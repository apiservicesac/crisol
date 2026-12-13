use std::sync::Arc;

use crisol_core::{ExternalIdentifier, GroupExpression};
use crisol_orm::{Environment, Registry};
use serde::Serialize;

use crate::{Capabilities, Capability, PermissionPolicy};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UserContext {
    pub user_id: i64,
    pub name: String,
    pub login: String,
    #[serde(rename = "lang")]
    pub language: String,
    #[serde(rename = "tz")]
    pub timezone: Option<String>,
    pub session_id: Option<i64>,
    pub company_id: i64,
    pub company_ids: Vec<i64>,
    pub group_ids: Vec<i64>,
    pub group_xml_ids: Vec<ExternalIdentifier>,
}

impl UserContext {
    pub const DEFAULT_LANGUAGE: &'static str = "en_US";

    pub fn settled_companies(company_id: i64, mut company_ids: Vec<i64>) -> (i64, Vec<i64>) {
        match company_ids.first() {
            None => {
                company_ids.push(company_id);
                (company_id, company_ids)
            }
            Some(first) if !company_ids.contains(&company_id) => (*first, company_ids),
            Some(_) => (company_id, company_ids),
        }
    }

    pub fn enter(&self, environment: Environment, policy: Arc<PermissionPolicy>) -> Environment {
        environment
            .with_context(|context| {
                let context = context
                    .with_user(self.user_id)
                    .with_companies(self.company_ids.clone())
                    .with_company(self.company_id)
                    .with_language(&self.language);
                let context = match &self.timezone {
                    Some(timezone) => context.with_timezone(timezone),
                    None => context,
                };
                match self.session_id {
                    Some(session_id) => context.with_session(session_id),
                    None => context,
                }
            })
            .with_access_policy(policy)
    }

    pub fn has_group(&self, group: &ExternalIdentifier) -> bool {
        self.group_xml_ids.contains(group)
    }

    pub fn has_capability(&self, registry: &Registry, capability: Capability) -> bool {
        Capabilities::group(registry, capability).is_some_and(|group| self.has_group(group))
    }

    pub fn matches_groups(&self, expression: &str) -> bool {
        GroupExpression::parse(expression)
            .matches(|group| self.group_xml_ids.iter().any(|known| *known == *group))
    }
}
