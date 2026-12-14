use crisol_core::CrisolError;
use crisol_module_base::services::{ConfigParameters, DatabaseSecret};
use crisol_orm::{Environment, OrmError};
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use subtle::ConstantTimeEq;

pub struct DigestUnsubscribeToken;

impl DigestUnsubscribeToken {
    pub const SCOPE: &'static str = "digest-unsubscribe";
    pub const PATH_PREFIX: &'static str = "/digest";

    pub async fn of(
        environment: &mut Environment,
        digest: i64,
        user: i64,
    ) -> Result<String, OrmError> {
        let secret = DatabaseSecret::value(environment).await?;
        let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes())
            .map_err(|error| OrmError::Core(CrisolError::Internal(error.to_string())))?;
        mac.update(format!("{}:{digest}:{user}", Self::SCOPE).as_bytes());
        Ok(mac
            .finalize()
            .into_bytes()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect())
    }

    pub async fn matches(
        environment: &mut Environment,
        digest: i64,
        user: i64,
        given: &str,
    ) -> Result<bool, OrmError> {
        let expected = Self::of(environment, digest, user).await?;
        Ok(bool::from(expected.as_bytes().ct_eq(given.as_bytes())))
    }

    pub async fn url(
        environment: &mut Environment,
        digest: i64,
        user: i64,
    ) -> Result<String, OrmError> {
        let token = Self::of(environment, digest, user).await?;
        let base = ConfigParameters::base_url(environment).await?;
        Ok(format!(
            "{base}{}/{digest}/unsubscribe?user_id={user}&token={token}",
            Self::PATH_PREFIX
        ))
    }
}
