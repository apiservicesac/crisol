use crisol_core::{Domain, Value};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::json;

use crate::models::{AnalyticApplicability, AnalyticPlan};

pub struct PlanApplicability;

impl PlanApplicability {
    pub const OPTIONAL: &'static str = "optional";
    pub const MANDATORY: &'static str = "mandatory";
    pub const UNAVAILABLE: &'static str = "unavailable";
    const DOMAIN_SCORE: i64 = 2;
    const COMPANY_SCORE: i64 = 1;

    pub async fn of(
        environment: &mut Environment,
        plan: i64,
        business_domain: &str,
        company: Option<i64>,
    ) -> Result<String, OrmError> {
        environment
            .as_superuser(async |environment| {
                let rows = environment
                    .browse(AnalyticPlan::NAME, vec![plan])
                    .read(environment, &["root_id", "default_applicability"])
                    .await?;
                let Some(row) = rows.first() else {
                    return Ok(Self::OPTIONAL.to_owned());
                };
                let root = row
                    .get("root_id")
                    .and_then(Value::as_integer)
                    .unwrap_or(plan);
                let mut default = row
                    .get("default_applicability")
                    .and_then(Value::as_text)
                    .unwrap_or(Self::OPTIONAL)
                    .to_owned();
                if root != plan {
                    let rows = environment
                        .browse(AnalyticPlan::NAME, vec![root])
                        .read(environment, &["default_applicability"])
                        .await?;
                    if let Some(text) = rows
                        .first()
                        .and_then(|row| row.get("default_applicability"))
                        .and_then(Value::as_text)
                    {
                        default = text.to_owned();
                    }
                }
                let candidates = environment
                    .search_read(
                        AnalyticApplicability::NAME,
                        &Domain::equal("analytic_plan_id", json!(root)),
                        &["business_domain", "company_id", "applicability"],
                        &SearchOptions::new(),
                    )
                    .await?;
                let best = candidates
                    .iter()
                    .filter_map(|candidate| {
                        let domain = candidate.get("business_domain").and_then(Value::as_text)?;
                        if domain != business_domain {
                            return None;
                        }
                        let owner = candidate.get("company_id").and_then(Value::as_integer);
                        let company_score = match (owner, company) {
                            (None, _) | (Some(_), None) => 0,
                            (Some(owner), Some(company)) if owner == company => Self::COMPANY_SCORE,
                            _ => return None,
                        };
                        Some((
                            Self::DOMAIN_SCORE + company_score,
                            candidate.get("applicability").and_then(Value::as_text)?,
                        ))
                    })
                    .max_by_key(|(score, _)| *score);
                Ok(best.map_or(default, |(_, applicability)| applicability.to_owned()))
            })
            .await
    }
}
