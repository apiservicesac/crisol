use chrono::{Duration, Utc};
use crisol_core::{Domain, DomainOperator, FieldValues, Value};
use crisol_module_base::models::Partner;
use crisol_module_base::services::ConfigParameters;
use crisol_orm::{Environment, OrmError, SearchOptions};
use crisol_security::SessionToken;
use serde_json::json;

pub struct SignupTokens;

impl SignupTokens {
    pub const SIGNUP: &'static str = "signup";
    pub const RESET: &'static str = "reset";
    pub const SIGNUP_VALIDITY_PARAMETER: &'static str = "auth_signup.signup.validity.hours";
    pub const RESET_VALIDITY_PARAMETER: &'static str = "auth_signup.reset_password.validity.hours";
    pub const SIGNUP_VALIDITY_HOURS: i64 = 144;
    pub const RESET_VALIDITY_HOURS: i64 = 4;

    pub async fn prepare(
        environment: &mut Environment,
        partner_id: i64,
        signup_type: &str,
    ) -> Result<String, OrmError> {
        let (parameter, default) = if signup_type == Self::RESET {
            (Self::RESET_VALIDITY_PARAMETER, Self::RESET_VALIDITY_HOURS)
        } else {
            (Self::SIGNUP_VALIDITY_PARAMETER, Self::SIGNUP_VALIDITY_HOURS)
        };
        let hours = ConfigParameters::get_int(environment, parameter)
            .await?
            .unwrap_or(default);
        let token = SessionToken::generate()
            .map_err(|error| crisol_core::CrisolError::Internal(error.to_string()))?;
        let written = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Partner::NAME, vec![partner_id])
                    .write(
                        environment,
                        FieldValues::new()
                            .with("signup_token", token.digest())
                            .with("signup_type", signup_type)
                            .with(
                                "signup_expiration",
                                Value::DateTime(Utc::now() + Duration::hours(hours)),
                            ),
                    )
                    .await
            })
            .await;
        written?;
        Ok(token.value().to_owned())
    }

    pub async fn partner(
        environment: &mut Environment,
        token: &str,
    ) -> Result<Option<i64>, OrmError> {
        if token.trim().is_empty() {
            return Ok(None);
        }
        let digest = SessionToken::from_value(token.trim()).digest();
        let domain = Domain::equal("signup_token", json!(digest)).and(Domain::condition(
            "signup_expiration",
            DomainOperator::Greater,
            json!(Utc::now().to_rfc3339()),
        ));
        let found = environment
            .as_superuser(async |environment| {
                environment
                    .search(Partner::NAME, &domain, &SearchOptions::new().limit(1))
                    .await
            })
            .await;
        Ok(found?.ids().first().copied())
    }

    pub async fn clear(environment: &mut Environment, partner_id: i64) -> Result<(), OrmError> {
        environment
            .as_superuser(async |environment| {
                environment
                    .browse(Partner::NAME, vec![partner_id])
                    .write(
                        environment,
                        FieldValues::new()
                            .with("signup_token", Value::Null)
                            .with("signup_type", Value::Null)
                            .with("signup_expiration", Value::Null),
                    )
                    .await
            })
            .await
    }
}
