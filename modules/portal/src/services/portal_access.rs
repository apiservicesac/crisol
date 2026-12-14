use crisol_core::{CrisolError, FieldValues, Value};
use crisol_module_base::services::ConfigParameters;
use crisol_orm::{Environment, OrmError};
use crisol_security::SessionToken;
use subtle::ConstantTimeEq;

pub struct PortalAccess;

impl PortalAccess {
    pub const TOKEN_FIELD: &'static str = "access_token";
    pub const TOKEN_QUERY: &'static str = "access_token";
    pub const DOCUMENT_PREFIX: &'static str = "/portal/document";

    pub fn path(model: &str, id: i64) -> String {
        format!("{}/{model}/{id}", Self::DOCUMENT_PREFIX)
    }

    pub fn shares_tokens(environment: &Environment, model: &str) -> bool {
        environment
            .registry()
            .model(model)
            .is_ok_and(|schema| schema.field(Self::TOKEN_FIELD).is_ok())
    }

    pub async fn ensure_token(
        environment: &mut Environment,
        model: &str,
        id: i64,
    ) -> Result<String, OrmError> {
        environment
            .as_superuser(async |environment| {
                let rows = environment
                    .browse(model, vec![id])
                    .read(environment, &[Self::TOKEN_FIELD])
                    .await?;
                if let Some(token) = rows
                    .first()
                    .and_then(|row| row.get(Self::TOKEN_FIELD))
                    .and_then(Value::as_text)
                    .filter(|token| !token.is_empty())
                {
                    return Ok(token.to_owned());
                }
                let token = SessionToken::generate()
                    .map_err(|error| CrisolError::Internal(error.to_string()))?
                    .value()
                    .to_owned();
                environment
                    .browse(model, vec![id])
                    .write(
                        environment,
                        FieldValues::new().with(Self::TOKEN_FIELD, token.as_str()),
                    )
                    .await?;
                Ok(token)
            })
            .await
    }

    pub async fn share_url(
        environment: &mut Environment,
        model: &str,
        id: i64,
    ) -> Result<String, OrmError> {
        let token = Self::ensure_token(environment, model, id).await?;
        let base = ConfigParameters::base_url(environment).await?;
        Ok(format!(
            "{base}{}?{}={token}",
            Self::path(model, id),
            Self::TOKEN_QUERY
        ))
    }

    pub async fn grants(
        environment: &mut Environment,
        model: &str,
        id: i64,
        given: &str,
    ) -> Result<bool, OrmError> {
        if given.is_empty() || !Self::shares_tokens(environment, model) {
            return Ok(false);
        }
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(model, vec![id])
                    .read(environment, &[Self::TOKEN_FIELD])
                    .await
            })
            .await;
        let Ok(rows) = rows else {
            return Ok(false);
        };
        let expected = rows
            .first()
            .and_then(|row| row.get(Self::TOKEN_FIELD))
            .and_then(Value::as_text)
            .unwrap_or_default();
        Ok(!expected.is_empty() && bool::from(expected.as_bytes().ct_eq(given.as_bytes())))
    }
}
