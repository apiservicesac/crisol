use chrono::{Duration, Utc};
use crisol_core::{CodeTerm, Domain, DomainOperator, FieldKind, Value};
use crisol_module_base::services::ConfigParameters;
use crisol_orm::SearchOptions;
use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_orm::{Environment, OrmError};
use serde_json::json;

use crate::models::Sms;

pub struct SmsSendingLimit;

impl SmsSendingLimit {
    pub const PARAMETER: &'static str = "sms.hourly_limit_per_user";
    pub const DEFAULT_PER_HOUR: i64 = 100;
    pub const REACHED: CodeTerm = CodeTerm::new(
        "sms",
        "You reached the limit of SMS you can send in an hour, please try again later.",
        file!(),
    );

    pub async fn ensure(environment: &mut Environment, count: usize) -> Result<(), OrmError> {
        let Some(user_id) = environment
            .enforces_access()
            .then(|| environment.context().user_id())
            .flatten()
        else {
            return Ok(());
        };
        let limit = ConfigParameters::get_int(environment, Self::PARAMETER)
            .await?
            .unwrap_or(Self::DEFAULT_PER_HOUR);
        if limit <= 0 {
            return Ok(());
        }
        Self::serialize(environment, user_id).await?;
        let since = Utc::now() - Duration::hours(1);
        let domain = Domain::equal("create_uid", json!(user_id)).and(Domain::condition(
            "create_date",
            DomainOperator::GreaterOrEqual,
            json!(since.to_rfc3339()),
        ));
        let sent = environment
            .as_superuser(async |environment| {
                environment
                    .search_count(Sms::NAME, &domain, &SearchOptions::new())
                    .await
            })
            .await;
        let wanted = i64::try_from(count).unwrap_or(i64::MAX);
        if sent?.saturating_add(wanted) > limit {
            return Err(environment.user_error(Self::REACHED));
        }
        Ok(())
    }

    async fn serialize(environment: &mut Environment, user_id: i64) -> Result<(), OrmError> {
        let mut parameters = SqlParameters::new();
        let kind = parameters.push_text(Self::PARAMETER);
        let user = parameters.push_value(&FieldKind::Integer, &Value::Integer(user_id))?;
        environment
            .fetch_all(SqlStatement::new(
                format!("SELECT pg_advisory_xact_lock(hashtext({kind}), ({user})::integer)"),
                parameters,
            ))
            .await?;
        Ok(())
    }
}
