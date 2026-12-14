use crisol_core::{BoxFuture, CodeTerm, Domain, FieldValues, UserMessage, Value};
use crisol_orm::{Environment, ModelSchema, OrmError, RecordObserver, SearchOptions};
use serde_json::json;

use super::{AnalyticDistribution, PlanApplicability};
use crate::AnalyticModule;
use crate::models::{AnalyticAccount, AnalyticPlan};

pub struct DistributionCheck;

impl DistributionCheck {
    pub const FIELD: &'static str = "analytic_distribution";
    pub const MALFORMED: CodeTerm = CodeTerm::new(
        AnalyticModule::NAME,
        "An analytic distribution maps analytic accounts to percentages.",
        file!(),
    );
    pub const UNKNOWN_ACCOUNT: CodeTerm = CodeTerm::new(
        AnalyticModule::NAME,
        "The analytic distribution uses an analytic account that does not exist: %s",
        file!(),
    );
    pub const MANDATORY_PLAN: CodeTerm = CodeTerm::new(
        AnalyticModule::NAME,
        "The analytic distribution must give 100% to the mandatory plan %s.",
        file!(),
    );

    async fn check(
        environment: &mut Environment,
        distributions: Vec<&Value>,
    ) -> Result<(), OrmError> {
        let mut accounts = Vec::new();
        for distribution in distributions {
            let Value::Json(distribution) = distribution else {
                if matches!(distribution, Value::Null) {
                    continue;
                }
                return Err(environment.user_error(Self::MALFORMED));
            };
            let Some(shares) = AnalyticDistribution::shares(distribution) else {
                return Err(environment.user_error(Self::MALFORMED));
            };
            accounts.extend(AnalyticDistribution::accounts(&shares));
        }
        accounts.sort_unstable();
        accounts.dedup();
        if accounts.is_empty() {
            return Ok(());
        }
        let existing = environment
            .as_superuser(async |environment| {
                environment
                    .search(
                        AnalyticAccount::NAME,
                        &Domain::is_in("id", json!(accounts))
                            .and(Domain::is_in("active", json!([true, false]))),
                        &SearchOptions::new(),
                    )
                    .await
            })
            .await?;
        match accounts
            .iter()
            .find(|account| !existing.ids().contains(account))
        {
            Some(missing) => Err(environment
                .user_error(UserMessage::new(Self::UNKNOWN_ACCOUNT).argument(missing.to_string()))),
            None => Ok(()),
        }
    }
}

impl DistributionCheck {
    const TOLERANCE: f64 = 0.01;
    const FULL: f64 = 100.0;

    pub async fn require_mandatory_plans(
        environment: &mut Environment,
        distribution: &serde_json::Value,
        business_domain: &str,
        company: Option<i64>,
    ) -> Result<(), OrmError> {
        let Some(shares) = AnalyticDistribution::shares(distribution) else {
            return Err(environment.user_error(Self::MALFORMED));
        };
        let accounts = AnalyticDistribution::accounts(&shares);
        let roots_of_accounts: std::collections::HashMap<i64, i64> = environment
            .as_superuser(async |environment| {
                environment
                    .browse(AnalyticAccount::NAME, accounts)
                    .read(environment, &["root_plan_id"])
                    .await
            })
            .await?
            .iter()
            .filter_map(|row| {
                Some((
                    row.get(ModelSchema::ID)?.as_integer()?,
                    row.get("root_plan_id")?.as_integer()?,
                ))
            })
            .collect();
        let roots = environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        AnalyticPlan::NAME,
                        &Domain::equal("parent_id", serde_json::Value::Bool(false)),
                        &["complete_name"],
                        &SearchOptions::new(),
                    )
                    .await
            })
            .await?;
        for root in roots {
            let Some(plan) = root.get(ModelSchema::ID).and_then(Value::as_integer) else {
                continue;
            };
            if PlanApplicability::of(environment, plan, business_domain, company).await?
                != PlanApplicability::MANDATORY
            {
                continue;
            }
            let total: f64 = shares
                .iter()
                .filter(|share| {
                    share
                        .accounts
                        .iter()
                        .any(|account| roots_of_accounts.get(account) == Some(&plan))
                })
                .map(|share| share.percentage)
                .sum();
            if (total - Self::FULL).abs() > Self::TOLERANCE {
                let name = root
                    .get("complete_name")
                    .and_then(Value::as_text)
                    .unwrap_or_default()
                    .to_owned();
                return Err(
                    environment.user_error(UserMessage::new(Self::MANDATORY_PLAN).argument(name))
                );
            }
        }
        Ok(())
    }
}

impl RecordObserver for DistributionCheck {
    fn observes(&self, schema: &ModelSchema) -> bool {
        schema.field(Self::FIELD).is_ok()
    }

    fn previous_fields(&self, _schema: &ModelSchema) -> Vec<String> {
        Vec::new()
    }

    fn created<'a>(
        &'a self,
        environment: &'a mut Environment,
        _model: &'a str,
        _ids: &'a [i64],
        values: &'a [FieldValues],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::check(
            environment,
            values
                .iter()
                .filter_map(|row| row.get(Self::FIELD))
                .collect(),
        ))
    }

    fn written<'a>(
        &'a self,
        environment: &'a mut Environment,
        _model: &'a str,
        _previous: &'a [FieldValues],
        values: &'a FieldValues,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::check(
            environment,
            values.get(Self::FIELD).into_iter().collect(),
        ))
    }

    fn unlinking<'a>(
        &'a self,
        _environment: &'a mut Environment,
        _model: &'a str,
        _ids: &'a [i64],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async { Ok(()) })
    }
}
