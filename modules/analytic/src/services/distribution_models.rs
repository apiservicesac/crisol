use std::collections::HashSet;

use crisol_core::{Domain, Value};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::{Map, Value as Json};

use crisol_module_base::models::Partner;

use super::AnalyticDistribution;
use crate::models::{AnalyticAccount, DistributionModel};

pub struct DistributionModels;

impl DistributionModels {
    const FIELDS: [&'static str; 4] = [
        "partner_id",
        "partner_category_id",
        "company_id",
        "analytic_distribution",
    ];

    pub async fn distribution(
        environment: &mut Environment,
        partner: Option<i64>,
        company: Option<i64>,
    ) -> Result<Json, OrmError> {
        environment
            .as_superuser(async |environment| {
                let categories = Self::partner_categories(environment, partner).await?;
                let models = environment
                    .search_read(
                        DistributionModel::NAME,
                        &Domain::all(),
                        &Self::FIELDS,
                        &SearchOptions::new(),
                    )
                    .await?;
                let mut merged = Map::new();
                let mut applied: HashSet<i64> = HashSet::new();
                for model in models {
                    let matches = Self::matches(model.get("partner_id"), partner)
                        && Self::matches(model.get("company_id"), company)
                        && model
                            .get("partner_category_id")
                            .and_then(Value::as_integer)
                            .is_none_or(|category| categories.contains(&category));
                    let Some(Value::Json(distribution)) = model.get("analytic_distribution") else {
                        continue;
                    };
                    if !matches {
                        continue;
                    }
                    let shares = AnalyticDistribution::shares(distribution).unwrap_or_default();
                    let roots =
                        Self::root_plans(environment, AnalyticDistribution::accounts(&shares))
                            .await?;
                    if roots.iter().any(|root| applied.contains(root)) {
                        continue;
                    }
                    applied.extend(roots);
                    AnalyticDistribution::merge(&mut merged, distribution);
                }
                Ok(if merged.is_empty() {
                    Json::Null
                } else {
                    Json::Object(merged)
                })
            })
            .await
    }

    fn matches(value: Option<&Value>, wanted: Option<i64>) -> bool {
        match value.and_then(Value::as_integer) {
            None => true,
            Some(id) => wanted == Some(id),
        }
    }

    async fn partner_categories(
        environment: &mut Environment,
        partner: Option<i64>,
    ) -> Result<Vec<i64>, OrmError> {
        let Some(partner) = partner else {
            return Ok(Vec::new());
        };
        let rows = environment
            .browse(Partner::NAME, vec![partner])
            .read(environment, &["category_id"])
            .await?;
        Ok(match rows.first().and_then(|row| row.get("category_id")) {
            Some(Value::Ids(ids)) => ids.clone(),
            _ => Vec::new(),
        })
    }

    async fn root_plans(
        environment: &mut Environment,
        accounts: Vec<i64>,
    ) -> Result<Vec<i64>, OrmError> {
        if accounts.is_empty() {
            return Ok(Vec::new());
        }
        let rows = environment
            .browse(AnalyticAccount::NAME, accounts)
            .read(environment, &["root_plan_id"])
            .await?;
        let mut roots: Vec<i64> = rows
            .iter()
            .filter_map(|row| row.get("root_plan_id").and_then(Value::as_integer))
            .collect();
        roots.sort_unstable();
        roots.dedup();
        Ok(roots)
    }
}
