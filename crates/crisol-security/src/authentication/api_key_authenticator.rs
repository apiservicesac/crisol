use chrono::{DateTime, Utc};
use crisol_core::{Domain, DomainOperator, FieldValues, Value};
use crisol_orm::{Environment, SearchOptions};
use serde_json::json;

use crate::{SecurityError, SessionToken, UserContext, UserContextLoader};

/// API keys (`res.users.apikeys`): generates them for the current user, keeping
/// only their hash, and logs requests in with `Authorization: Bearer <key>`.
pub struct ApiKeyAuthenticator;

impl ApiKeyAuthenticator {
    pub const API_KEY_MODEL: &'static str = "res.users.apikeys";
    /// Characters of the key stored in clear to find it, as Odoo's `INDEX_SIZE`.
    pub const INDEX_LENGTH: usize = 8;
    /// The scope a key needs to use the JSON API; keys without scope work everywhere.
    pub const API_SCOPE: &'static str = "rpc";

    /// Creates a key for `user_id` and returns it: it cannot be read again.
    pub async fn generate(
        environment: &mut Environment,
        user_id: i64,
        name: &str,
        scope: Option<&str>,
        expiration_date: Option<DateTime<Utc>>,
    ) -> Result<String, SecurityError> {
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
            .with("index", &key.value()[..Self::INDEX_LENGTH])
            .with("key", key.digest());
        let created = environment
            .as_superuser(async |environment| {
                environment.create(Self::API_KEY_MODEL, vec![values]).await
            })
            .await;
        created?;
        Ok(key.value().to_owned())
    }

    /// The user a key logs in, when it exists, has not expired and its scope
    /// allows the API.
    pub async fn resolve(
        environment: &mut Environment,
        key: &str,
    ) -> Result<UserContext, SecurityError> {
        if key.len() <= Self::INDEX_LENGTH || !key.is_ascii() {
            return Err(SecurityError::NotAuthenticated);
        }
        let token = SessionToken::from_value(key);
        let domain = Domain::condition(
            "index",
            DomainOperator::Equal,
            json!(&key[..Self::INDEX_LENGTH]),
        )
        .and(Domain::condition(
            "key",
            DomainOperator::Equal,
            json!(token.digest()),
        ));
        let keys = environment
            .search_read(
                Self::API_KEY_MODEL,
                &domain,
                &["user_id", "scope", "expiration_date"],
                &SearchOptions::new().limit(1),
            )
            .await?;
        let found = keys.first().ok_or(SecurityError::NotAuthenticated)?;
        let expired = matches!(found.get("expiration_date"), Some(Value::DateTime(moment)) if *moment <= Utc::now());
        let scoped_elsewhere = found
            .get("scope")
            .and_then(Value::as_text)
            .is_some_and(|scope| !scope.is_empty() && scope != Self::API_SCOPE);
        if expired || scoped_elsewhere {
            return Err(SecurityError::NotAuthenticated);
        }
        let user_id = found
            .get("user_id")
            .and_then(Value::as_integer)
            .ok_or(SecurityError::NotAuthenticated)?;
        UserContextLoader::load(environment, user_id).await
    }
}
