use std::collections::BTreeSet;

use crisol_core::{CodeTerm, Domain, FieldValues, Value};
use crisol_module_mail::services::{EmailLayout, MessagePoster, PostedMessage};
use crisol_orm::{Environment, ModelSchema, OrmError, SearchOptions};
use serde_json::json;

use super::{PhoneCountries, PhoneNumbers};
use crate::PhoneValidationModule;
use crate::models::PhoneBlacklist;

pub struct PhoneBlacklistEntries;

impl PhoneBlacklistEntries {
    pub const INVALID: CodeTerm = CodeTerm::new(
        PhoneValidationModule::NAME,
        "Invalid phone number.",
        file!(),
    );
    pub const UNBLOCKED: CodeTerm =
        CodeTerm::new(PhoneValidationModule::NAME, "Unblock Reason: %s", file!());
    pub const MESSAGES: [CodeTerm; 2] = [Self::INVALID, Self::UNBLOCKED];

    pub async fn sanitized(
        environment: &mut Environment,
        number: &str,
    ) -> Result<Option<String>, OrmError> {
        let trimmed = number.trim();
        if trimmed.is_empty() {
            return Ok(None);
        }
        let country = PhoneCountries::of_company(environment)
            .await?
            .unwrap_or_default();
        Ok(PhoneNumbers::sanitize(trimmed, &country))
    }

    pub async fn blacklisted(
        environment: &mut Environment,
        numbers: &[String],
    ) -> Result<BTreeSet<String>, OrmError> {
        if numbers.is_empty() {
            return Ok(BTreeSet::new());
        }
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        PhoneBlacklist::NAME,
                        &Domain::is_in("number", json!(numbers)),
                        &["number"],
                        &SearchOptions::new(),
                    )
                    .await
            })
            .await?;
        Ok(rows
            .iter()
            .filter_map(|row| {
                row.get("number")
                    .and_then(Value::as_text)
                    .map(str::to_owned)
            })
            .collect())
    }

    pub async fn is_blacklisted(
        environment: &mut Environment,
        number: &str,
    ) -> Result<bool, OrmError> {
        let Some(sanitized) = Self::sanitized(environment, number).await? else {
            return Ok(false);
        };
        Ok(!Self::blacklisted(environment, &[sanitized])
            .await?
            .is_empty())
    }

    pub async fn add(environment: &mut Environment, number: &str) -> Result<i64, OrmError> {
        let sanitized = Self::sanitized(environment, number)
            .await?
            .ok_or_else(|| environment.user_error(Self::INVALID))?;
        environment
            .as_superuser(async |environment| {
                let domain = Domain::equal("number", json!(sanitized))
                    .and(Domain::is_in(ModelSchema::ACTIVE, json!([true, false])));
                let existing = environment
                    .search(
                        PhoneBlacklist::NAME,
                        &domain,
                        &SearchOptions::new().limit(1),
                    )
                    .await?;
                if let Some(id) = existing.ids().first().copied() {
                    existing
                        .write(
                            environment,
                            FieldValues::new().with(ModelSchema::ACTIVE, true),
                        )
                        .await?;
                    return Ok(id);
                }
                Ok(environment
                    .create(
                        PhoneBlacklist::NAME,
                        vec![FieldValues::new().with("number", sanitized.as_str())],
                    )
                    .await?
                    .ids()[0])
            })
            .await
    }

    pub async fn remove(
        environment: &mut Environment,
        number: &str,
        reason: Option<&str>,
    ) -> Result<(), OrmError> {
        let sanitized = Self::sanitized(environment, number)
            .await?
            .ok_or_else(|| environment.user_error(Self::INVALID))?;
        let found = environment
            .search(
                PhoneBlacklist::NAME,
                &Domain::equal("number", json!(sanitized)),
                &SearchOptions::new(),
            )
            .await?;
        if let Some(reason) = reason.map(str::trim).filter(|reason| !reason.is_empty()) {
            let body = environment
                .translate(&Self::UNBLOCKED)
                .replace("%s", &EmailLayout::escape(reason));
            for id in found.ids().to_vec() {
                MessagePoster::post(
                    environment,
                    PhoneBlacklist::NAME,
                    id,
                    &PostedMessage::note(&body),
                )
                .await?;
            }
        }
        found
            .write(
                environment,
                FieldValues::new().with(ModelSchema::ACTIVE, false),
            )
            .await
    }
}
