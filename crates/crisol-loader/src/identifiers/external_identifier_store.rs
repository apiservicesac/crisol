use std::collections::HashMap;

use crisol_core::{Domain, DomainParser, FieldValues, Value};
use crisol_orm::{Environment, SearchOptions};
use serde_json::json;

use crate::{ExternalIdentifier, LoaderError};

/// Reads and writes `ir.model.data`.
pub struct ExternalIdentifierStore;

impl ExternalIdentifierStore {
    pub const MODEL: &'static str = "ir.model.data";

    /// `(model, record id, noupdate)` of an identifier, if it exists.
    pub async fn lookup(
        environment: &mut Environment,
        identifier: &ExternalIdentifier,
    ) -> Result<Option<(String, i64, bool)>, LoaderError> {
        let domain = DomainParser::parse(&json!([
            ["module", "=", identifier.module],
            ["name", "=", identifier.name]
        ]))?;
        let rows = environment
            .search_read(
                Self::MODEL,
                &domain,
                &["model", "res_id", "noupdate"],
                &SearchOptions::new().limit(1),
            )
            .await?;
        Ok(rows.first().and_then(|row| {
            let model = row.get("model").and_then(Value::as_text)?.to_owned();
            let record_id = row.get("res_id").and_then(Value::as_integer)?;
            let noupdate = row.get("noupdate") == Some(&Value::Boolean(true));
            Some((model, record_id, noupdate))
        }))
    }

    pub async fn record_id(
        environment: &mut Environment,
        identifier: &ExternalIdentifier,
    ) -> Result<i64, LoaderError> {
        Self::lookup(environment, identifier)
            .await?
            .map(|(_, record_id, _)| record_id)
            .ok_or_else(|| LoaderError::UnknownExternalIdentifier(identifier.to_string()))
    }

    pub async fn register(
        environment: &mut Environment,
        identifier: &ExternalIdentifier,
        model: &str,
        record_id: i64,
        noupdate: bool,
    ) -> Result<(), LoaderError> {
        let values = FieldValues::new()
            .with("module", identifier.module.as_str())
            .with("name", identifier.name.as_str())
            .with("model", model)
            .with("res_id", record_id)
            .with("noupdate", noupdate);
        environment.create(Self::MODEL, vec![values]).await?;
        Ok(())
    }

    /// Identifiers of the given records of one model, as `module.name`.
    pub async fn names_of(
        environment: &mut Environment,
        model: &str,
        record_ids: &[i64],
    ) -> Result<HashMap<i64, String>, LoaderError> {
        let domain =
            Domain::condition("model", crisol_core::DomainOperator::Equal, json!(model)).and(
                Domain::condition("res_id", crisol_core::DomainOperator::In, json!(record_ids)),
            );
        let rows = environment
            .search_read(
                Self::MODEL,
                &domain,
                &["module", "name", "res_id"],
                &SearchOptions::new(),
            )
            .await?;
        Ok(rows
            .iter()
            .filter_map(|row| {
                let module = row.get("module").and_then(Value::as_text)?;
                let name = row.get("name").and_then(Value::as_text)?;
                Some((
                    row.get("res_id").and_then(Value::as_integer)?,
                    format!("{module}.{name}"),
                ))
            })
            .collect())
    }

    /// Registers identifiers in bulk: the missing ones are created in one
    /// batch, the ones pointing elsewhere are moved to their record.
    pub async fn register_all(
        environment: &mut Environment,
        identifiers: &[(ExternalIdentifier, &str, i64)],
    ) -> Result<(), LoaderError> {
        let models: Vec<&str> = identifiers.iter().map(|(_, model, _)| *model).collect();
        let domain = Domain::condition("model", crisol_core::DomainOperator::In, json!(models));
        let rows = environment
            .search_read(
                Self::MODEL,
                &domain,
                &["module", "name", "res_id"],
                &SearchOptions::new(),
            )
            .await?;
        let existing: HashMap<(String, String), (i64, i64)> = rows
            .iter()
            .filter_map(|row| {
                let module = row.get("module").and_then(Value::as_text)?.to_owned();
                let name = row.get("name").and_then(Value::as_text)?.to_owned();
                let id = row.get("id").and_then(Value::as_integer)?;
                let record_id = row.get("res_id").and_then(Value::as_integer)?;
                Some(((module, name), (id, record_id)))
            })
            .collect();
        let mut missing = Vec::new();
        for (identifier, model, record_id) in identifiers {
            let key = (identifier.module.clone(), identifier.name.clone());
            match existing.get(&key) {
                Some((_, known)) if known == record_id => {}
                Some((id, _)) => {
                    environment
                        .browse(Self::MODEL, vec![*id])
                        .write(environment, FieldValues::new().with("res_id", *record_id))
                        .await?;
                }
                None => missing.push(
                    FieldValues::new()
                        .with("module", identifier.module.as_str())
                        .with("name", identifier.name.as_str())
                        .with("model", *model)
                        .with("res_id", *record_id),
                ),
            }
        }
        if !missing.is_empty() {
            environment.create(Self::MODEL, missing).await?;
        }
        Ok(())
    }
}
