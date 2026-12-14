use crisol_core::CrisolError;
use crisol_orm::{Environment, OrmError};
use crisol_security::SessionToken;

use super::ConfigParameters;

pub struct DatabaseSecret;

impl DatabaseSecret {
    pub const PARAMETER: &'static str = "database.secret";

    pub async fn value(environment: &mut Environment) -> Result<String, OrmError> {
        environment
            .as_superuser(async |environment| {
                if let Some(secret) =
                    ConfigParameters::get_str(environment, Self::PARAMETER).await?
                {
                    return Ok(secret);
                }
                let secret = SessionToken::generate()
                    .map_err(|error| CrisolError::Internal(error.to_string()))?
                    .value()
                    .to_owned();
                ConfigParameters::set_str(environment, Self::PARAMETER, Some(&secret)).await?;
                Ok(secret)
            })
            .await
    }
}
