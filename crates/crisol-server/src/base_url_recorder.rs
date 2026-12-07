use axum::http::HeaderMap;
use crisol_core::{Domain, DomainOperator, FieldValues, Value};
use crisol_orm::{Environment, SearchOptions};
use serde_json::json;

use crate::ApiError;

/// Saves the address administrators reach the server at as `web.base.url`
/// when they log in, as Odoo does, unless `web.base.url.freeze` is set: the
/// links of emails (signup, notifications) are built from it.
pub struct BaseUrlRecorder;

impl BaseUrlRecorder {
    pub const MODEL: &'static str = "ir.config_parameter";
    pub const PARAMETER: &'static str = "web.base.url";
    pub const FREEZE_PARAMETER: &'static str = "web.base.url.freeze";
    pub const SYSTEM_GROUP: &'static str = "base.group_system";
    pub const FORWARDED_PROTOCOL: &'static str = "x-forwarded-proto";
    pub const FORWARDED_HOST: &'static str = "x-forwarded-host";

    pub async fn record(
        environment: &mut Environment,
        headers: &HeaderMap,
    ) -> Result<(), ApiError> {
        let Some(url) = Self::url(headers) else {
            return Ok(());
        };
        let frozen = Self::value(environment, Self::FREEZE_PARAMETER)
            .await?
            .is_some_and(|value| matches!(value.trim().to_lowercase().as_str(), "true" | "1"));
        if frozen {
            return Ok(());
        }
        let domain = Domain::condition("key", DomainOperator::Equal, json!(Self::PARAMETER));
        let existing = environment
            .search(Self::MODEL, &domain, &SearchOptions::new())
            .await?;
        if existing.is_empty() {
            environment
                .create(
                    Self::MODEL,
                    vec![
                        FieldValues::new()
                            .with("key", Self::PARAMETER)
                            .with("value", url),
                    ],
                )
                .await?;
        } else {
            existing
                .write(environment, FieldValues::new().with("value", url))
                .await?;
        }
        Ok(())
    }

    /// `scheme://host` of the request, through a reverse proxy's headers.
    fn url(headers: &HeaderMap) -> Option<String> {
        let header = |name: &str| {
            headers
                .get(name)
                .and_then(|value| value.to_str().ok())
                .map(|value| {
                    value
                        .split(',')
                        .next()
                        .unwrap_or_default()
                        .trim()
                        .to_owned()
                })
                .filter(|value| !value.is_empty())
        };
        let host = header(Self::FORWARDED_HOST).or_else(|| header("host"))?;
        let scheme = header(Self::FORWARDED_PROTOCOL).unwrap_or_else(|| "http".to_owned());
        Some(format!("{scheme}://{host}"))
    }

    async fn value(environment: &mut Environment, key: &str) -> Result<Option<String>, ApiError> {
        let domain = Domain::condition("key", DomainOperator::Equal, json!(key));
        let rows = environment
            .search_read(
                Self::MODEL,
                &domain,
                &["value"],
                &SearchOptions::new().limit(1),
            )
            .await?;
        Ok(rows
            .first()
            .and_then(|row| row.get("value"))
            .and_then(Value::as_text)
            .map(str::to_owned))
    }
}
