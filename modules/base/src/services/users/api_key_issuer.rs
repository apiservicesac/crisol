use chrono::{DateTime, Utc};
use crisol_core::{FieldValues, Value};
use crisol_orm::{Environment, OrmError};
use crisol_security::{ApiKeyAuthenticator, SessionToken};

use crate::models::ApiKey;

pub struct ApiKeyIssuer;

impl ApiKeyIssuer {
    pub async fn issue(
        environment: &mut Environment,
        user_id: i64,
        name: &str,
        scope: Option<&str>,
        expiration_date: Option<DateTime<Utc>>,
    ) -> Result<String, OrmError> {
        let key = SessionToken::generate()?;
        let values = FieldValues::new()
            .with("name", name)
            .with("user_id", user_id)
            .with(
                "scope",
                scope
                    .filter(|scope| !scope.is_empty())
                    .map_or(Value::Null, Value::from),
            )
            .with(
                "expiration_date",
                expiration_date.map_or(Value::Null, Value::DateTime),
            )
            .with("index", &key.value()[..ApiKeyAuthenticator::INDEX_LENGTH])
            .with("key", key.digest());
        environment
            .as_superuser(async |environment| environment.create(ApiKey::NAME, vec![values]).await)
            .await?;
        Ok(key.value().to_owned())
    }
}
