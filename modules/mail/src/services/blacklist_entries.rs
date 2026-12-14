use std::collections::BTreeSet;

use crisol_core::{CodeTerm, Domain, FieldValues, Value};
use crisol_orm::{Environment, ModelSchema, OrmError, SearchOptions};
use serde_json::json;

use super::{EmailLayout, EmailNormalizer, MessagePoster, PostedMessage};
use crate::MailModule;
use crate::models::Blacklist;

pub struct BlacklistEntries;

impl BlacklistEntries {
    pub const INVALID: CodeTerm =
        CodeTerm::new(MailModule::NAME, "Invalid email address.", file!());
    pub const UNBLOCKED: CodeTerm = CodeTerm::new(MailModule::NAME, "Unblock Reason: %s", file!());
    pub const MESSAGES: [CodeTerm; 2] = [Self::INVALID, Self::UNBLOCKED];

    pub async fn blacklisted(
        environment: &mut Environment,
        emails: &[String],
    ) -> Result<BTreeSet<String>, OrmError> {
        if emails.is_empty() {
            return Ok(BTreeSet::new());
        }
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        Blacklist::NAME,
                        &Domain::is_in("email", json!(emails)),
                        &["email"],
                        &SearchOptions::new(),
                    )
                    .await
            })
            .await?;
        Ok(rows
            .iter()
            .filter_map(|row| row.get("email").and_then(Value::as_text).map(str::to_owned))
            .collect())
    }

    pub async fn add(environment: &mut Environment, email: &str) -> Result<i64, OrmError> {
        let email = EmailNormalizer::normalize(email)
            .ok_or_else(|| environment.user_error(Self::INVALID))?;
        environment
            .as_superuser(async |environment| {
                let domain = Domain::equal("email", json!(email))
                    .and(Domain::is_in(ModelSchema::ACTIVE, json!([true, false])));
                let existing = environment
                    .search(Blacklist::NAME, &domain, &SearchOptions::new().limit(1))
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
                let created = environment
                    .create(
                        Blacklist::NAME,
                        vec![FieldValues::new().with("email", email.as_str())],
                    )
                    .await?;
                Ok(created.ids()[0])
            })
            .await
    }

    pub async fn remove(
        environment: &mut Environment,
        email: &str,
        reason: Option<&str>,
    ) -> Result<(), OrmError> {
        let email = EmailNormalizer::normalize(email)
            .ok_or_else(|| environment.user_error(Self::INVALID))?;
        let found = environment
            .search(
                Blacklist::NAME,
                &Domain::equal("email", json!(email)),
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
                    Blacklist::NAME,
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
