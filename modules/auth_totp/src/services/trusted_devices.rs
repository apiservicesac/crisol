use chrono::{Duration, Utc};
use crisol_core::{Domain, DomainOperator, FieldValues, Value};
use crisol_module_base::services::ConfigParameters;
use crisol_orm::{Environment, OrmError, SearchOptions};
use crisol_security::SessionToken;
use serde_json::{Value as Json, json};

use crate::models::TrustedDevice;

pub struct TrustedDevices;

impl TrustedDevices {
    pub const AGE_PARAMETER: &'static str = "auth_totp.trusted_device_age";
    pub const COOKIE: &'static str = "td_id";
    pub const DEFAULT_AGE_DAYS: i64 = 90;

    pub async fn trust(
        environment: &mut Environment,
        user_id: i64,
        name: &str,
    ) -> Result<Json, OrmError> {
        let days = ConfigParameters::get_int(environment, Self::AGE_PARAMETER)
            .await?
            .filter(|days| *days > 0)
            .unwrap_or(Self::DEFAULT_AGE_DAYS);
        let key = SessionToken::generate().map_err(|error| {
            OrmError::Core(crisol_core::CrisolError::Internal(error.to_string()))
        })?;
        let created = environment
            .as_superuser(async |environment| {
                environment
                    .create(
                        TrustedDevice::NAME,
                        vec![
                            FieldValues::new()
                                .with("name", name)
                                .with("user_id", user_id)
                                .with("key", key.digest())
                                .with(
                                    "expiration_date",
                                    Value::DateTime(Utc::now() + Duration::days(days)),
                                ),
                        ],
                    )
                    .await
            })
            .await;
        created?;
        Ok(json!({ "key": key.value(), "max_age": days * 24 * 3600 }))
    }

    pub async fn is_trusted(
        environment: &mut Environment,
        user_id: i64,
        key: &str,
    ) -> Result<bool, OrmError> {
        if key.trim().is_empty() {
            return Ok(false);
        }
        let domain = Domain::equal("user_id", json!(user_id))
            .and(Domain::equal(
                "key",
                json!(SessionToken::from_value(key.trim()).digest()),
            ))
            .and(
                Domain::equal("expiration_date", json!(false)).or(Domain::condition(
                    "expiration_date",
                    DomainOperator::Greater,
                    json!(Utc::now().to_rfc3339()),
                )),
            );
        let count = environment
            .as_superuser(async |environment| {
                environment
                    .search_count(TrustedDevice::NAME, &domain, &SearchOptions::new())
                    .await
            })
            .await;
        Ok(count? > 0)
    }

    pub async fn revoke(environment: &mut Environment, user_ids: &[i64]) -> Result<(), OrmError> {
        let domain = Domain::is_in("user_id", json!(user_ids));

        environment
            .as_superuser(async |environment| {
                let devices = environment
                    .search(TrustedDevice::NAME, &domain, &SearchOptions::new())
                    .await?;
                devices.unlink(environment).await
            })
            .await
    }
}
