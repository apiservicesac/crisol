use std::collections::HashMap;

use crisol_core::typed::TypedModel;
use crisol_core::{Domain, ExternalIdentifier, FieldValues, Value};
use serde_json::json;

use super::ExternalIdentifierRecord;
use crate::{Environment, OrmError, SearchOptions};

pub struct ExternalIdentifierStore;

impl ExternalIdentifierStore {
    pub async fn lookup(
        environment: &mut Environment,
        identifier: &ExternalIdentifier,
    ) -> Result<Option<ExternalIdentifierRecord>, OrmError> {
        let options = SearchOptions::new().limit(1);
        let found = Self::search(environment, &Self::domain(identifier), &options).await?;
        Ok(found.into_iter().next())
    }

    pub async fn search(
        environment: &mut Environment,
        domain: &Domain,
        options: &SearchOptions,
    ) -> Result<Vec<ExternalIdentifierRecord>, OrmError> {
        let rows = environment
            .search_read(
                ExternalIdentifierRecord::NAME,
                domain,
                ExternalIdentifierRecord::FIELD_NAMES,
                options,
            )
            .await?;
        Ok(rows
            .iter()
            .map(ExternalIdentifierRecord::from_values)
            .collect::<Result<_, _>>()?)
    }

    pub(crate) async fn resolve(
        environment: &mut Environment,
        identifier: &ExternalIdentifier,
        model: Option<&str>,
    ) -> Result<Option<i64>, OrmError> {
        let mut domain = Self::domain(identifier);
        if let Some(model) = model {
            domain = domain.and(Domain::equal("model", json!(model)));
        }
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        ExternalIdentifierRecord::NAME,
                        &domain,
                        &["res_id"],
                        &SearchOptions::new().limit(1),
                    )
                    .await
            })
            .await?;
        Ok(rows
            .first()
            .and_then(|row| row.get("res_id").and_then(Value::as_integer)))
    }

    fn domain(identifier: &ExternalIdentifier) -> Domain {
        Domain::equal("module", json!(identifier.module()))
            .and(Domain::equal("name", json!(identifier.name())))
    }

    pub async fn register(
        environment: &mut Environment,
        identifier: &ExternalIdentifier,
        model: &str,
        record_id: i64,
        noupdate: bool,
    ) -> Result<(), OrmError> {
        let values = FieldValues::new()
            .with("module", identifier.module())
            .with("name", identifier.name())
            .with("model", model)
            .with("res_id", record_id)
            .with("noupdate", noupdate);
        environment
            .create(ExternalIdentifierRecord::NAME, vec![values])
            .await?;
        Ok(())
    }

    pub async fn identifiers_of(
        environment: &mut Environment,
        model: &str,
        record_ids: &[i64],
    ) -> Result<HashMap<i64, ExternalIdentifier>, OrmError> {
        let domain =
            Domain::equal("model", json!(model)).and(Domain::is_in("res_id", json!(record_ids)));
        let found = Self::search(environment, &domain, &SearchOptions::new()).await?;
        Ok(found
            .iter()
            .map(|record| (record.res_id, record.identifier()))
            .collect())
    }

    pub async fn register_all(
        environment: &mut Environment,
        identifiers: &[(ExternalIdentifier, &str, i64)],
    ) -> Result<(), OrmError> {
        let models: Vec<&str> = identifiers.iter().map(|(_, model, _)| *model).collect();
        let domain = Domain::is_in("model", json!(models));
        let found = Self::search(environment, &domain, &SearchOptions::new()).await?;
        let existing: HashMap<ExternalIdentifier, (i64, i64)> = found
            .iter()
            .map(|record| (record.identifier(), (record.id, record.res_id)))
            .collect();
        let mut missing = Vec::new();
        for (identifier, model, record_id) in identifiers {
            match existing.get(identifier) {
                Some((_, known)) if known == record_id => {}
                Some((id, _)) => {
                    environment
                        .browse(ExternalIdentifierRecord::NAME, vec![*id])
                        .write(environment, FieldValues::new().with("res_id", *record_id))
                        .await?;
                }
                None => missing.push(
                    FieldValues::new()
                        .with("module", identifier.module())
                        .with("name", identifier.name())
                        .with("model", *model)
                        .with("res_id", *record_id),
                ),
            }
        }
        if !missing.is_empty() {
            environment
                .create(ExternalIdentifierRecord::NAME, missing)
                .await?;
        }
        Ok(())
    }
}
