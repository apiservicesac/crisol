use axum::http::HeaderMap;
use crisol_security::UserContext;

use super::RequestHeaders;

pub(crate) struct ActiveCompanies;

impl ActiveCompanies {
    pub(crate) const HEADER: &'static str = "x-crisol-companies";

    pub(crate) fn narrowed(headers: &HeaderMap, user: &UserContext) -> Option<UserContext> {
        let requested = RequestHeaders::text(headers, Self::HEADER)?;
        let mut active: Vec<i64> = Vec::new();
        for company in requested
            .split(',')
            .filter_map(|id| id.trim().parse::<i64>().ok())
        {
            if user.company_ids.contains(&company) && !active.contains(&company) {
                active.push(company);
            }
        }
        let current = *active.first()?;
        if current == user.company_id && active == user.company_ids {
            return None;
        }
        Some(UserContext {
            company_id: current,
            company_ids: active,
            ..user.clone()
        })
    }
}
