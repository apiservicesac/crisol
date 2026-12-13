use chrono::{Duration, Utc};
use crisol_core::{CodeTerm, Domain, FieldKind, FieldValues, Value};
use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::json;

use crate::AuthTotpModule;
use crate::models::{RateLimitLog, RateLimitType};

pub struct TotpRateLimit;

impl TotpRateLimit {
    pub const LIMIT: i64 = 5;
    pub const INTERVAL_SECONDS: i64 = 3600;
    pub const CODE_CHECK_REACHED: CodeTerm = CodeTerm::new(
        AuthTotpModule::NAME,
        "You reached the limit of code verifications for your account, please try again later.",
        file!(),
    );
    pub const SEND_EMAIL_REACHED: CodeTerm = CodeTerm::new(
        AuthTotpModule::NAME,
        "You reached the limit of authentication mails sent for your account, please try again later.",
        file!(),
    );

    pub async fn attempt(
        environment: &mut Environment,
        user_id: i64,
        limit_type: RateLimitType,
        ip: Option<&str>,
    ) -> Result<Option<String>, OrmError> {
        let since = Utc::now() - Duration::seconds(Self::INTERVAL_SECONDS);
        let domain = Domain::equal("user_id", json!(user_id))
            .and(Domain::equal(
                RateLimitLog::FIELD_LIMIT_TYPE,
                json!(limit_type.code()),
            ))
            .and(Domain::since("create_date", since));
        Self::serialize(environment, user_id, limit_type).await?;

        environment
            .as_superuser(async |environment| {
                if environment
                    .search_count(RateLimitLog::NAME, &domain, &SearchOptions::new())
                    .await?
                    >= Self::LIMIT
                {
                    let term = match limit_type {
                        RateLimitType::SendEmail => Self::SEND_EMAIL_REACHED,
                        RateLimitType::CodeCheck => Self::CODE_CHECK_REACHED,
                    };
                    return Ok(Some(environment.translate(&term)));
                }
                let mut values = FieldValues::new()
                    .with("user_id", user_id)
                    .with(RateLimitLog::FIELD_LIMIT_TYPE, limit_type.code());
                if let Some(ip) = ip {
                    values.insert("ip", Value::from(ip));
                }
                environment.create(RateLimitLog::NAME, vec![values]).await?;
                Ok(None)
            })
            .await
    }

    async fn serialize(
        environment: &mut Environment,
        user_id: i64,
        limit_type: RateLimitType,
    ) -> Result<(), OrmError> {
        let mut parameters = SqlParameters::new();
        let kind = parameters.push_text(&format!("{}:{}", RateLimitLog::NAME, limit_type.code()));
        let user = parameters.push_value(&FieldKind::Integer, &Value::Integer(user_id))?;
        environment
            .fetch_all(SqlStatement::new(
                format!("SELECT pg_advisory_xact_lock(hashtext({kind}), ({user})::integer)"),
                parameters,
            ))
            .await?;
        Ok(())
    }

    pub async fn purge(
        environment: &mut Environment,
        user_id: i64,
        limit_type: RateLimitType,
    ) -> Result<(), OrmError> {
        let domain = Domain::equal("user_id", json!(user_id)).and(Domain::equal(
            RateLimitLog::FIELD_LIMIT_TYPE,
            json!(limit_type.code()),
        ));

        environment
            .as_superuser(async |environment| {
                let attempts = environment
                    .search(RateLimitLog::NAME, &domain, &SearchOptions::new())
                    .await?;
                attempts.unlink(environment).await
            })
            .await
    }
}
