use std::collections::BTreeSet;

use crisol_core::{Domain, DomainOperator, Value};
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, SearchOptions};
use serde_json::json;

use crate::{
    ExternalIdentifier, ExternalIdentifierStore, InstallReport, LoadedIdentifiers, LoaderError,
};

/// Deletes the records the updated modules no longer ship (Odoo's
/// `ir.model.data._process_end`): a record whose external identifier
/// belongs to one of the modules, is not `noupdate` and was not loaded by
/// their data files this time is removed with its identifier, newest first.
/// A record that cannot be removed (a `restrict` link points at it) keeps
/// its identifier and is reported instead of failing the update. A record
/// with identifiers of other modules only loses this one. Uninstalling a
/// module removes all its records the same way (`remove_module_data`).
pub struct OrphanCleaner;

impl OrphanCleaner {
    /// Rows the reflection (`ModelReflector`) keeps itself.
    pub const REFLECTION_MODELS: [&'static str; 3] =
        ["ir.model", "ir.model.fields", "ir.model.fields.selection"];
    const SAVEPOINT: &'static str = "crisol_orphan_cleanup";

    pub async fn clean(
        environment: &mut Environment,
        modules: &[String],
        loaded: &LoadedIdentifiers,
        report: &mut InstallReport,
    ) -> Result<(), LoaderError> {
        let domain = Domain::condition("module", DomainOperator::In, json!(modules)).and(
            Domain::condition("noupdate", DomainOperator::NotEqual, json!(true)),
        );
        Self::remove_unloaded(environment, &domain, loaded, report).await
    }

    /// Removes every record of modules being uninstalled, `noupdate` ones
    /// included (Odoo's `_module_data_uninstall`); tables and columns stay.
    pub async fn remove_module_data(
        environment: &mut Environment,
        modules: &[String],
        report: &mut InstallReport,
    ) -> Result<(), LoaderError> {
        let domain = Domain::condition("module", DomainOperator::In, json!(modules));
        Self::remove_unloaded(environment, &domain, &LoadedIdentifiers::new(), report).await
    }

    async fn remove_unloaded(
        environment: &mut Environment,
        domain: &Domain,
        loaded: &LoadedIdentifiers,
        report: &mut InstallReport,
    ) -> Result<(), LoaderError> {
        let rows = environment
            .search_read(
                ExternalIdentifierStore::MODEL,
                domain,
                &["module", "name", "model", "res_id"],
                &SearchOptions::new().order("id desc"),
            )
            .await?;
        let mut dropped = BTreeSet::new();
        for row in rows {
            let (Some(id), Some(module), Some(name), Some(model), Some(record_id)) = (
                row.get("id").and_then(Value::as_integer),
                row.get("module").and_then(Value::as_text),
                row.get("name").and_then(Value::as_text),
                row.get("model").and_then(Value::as_text),
                row.get("res_id").and_then(Value::as_integer),
            ) else {
                continue;
            };
            let identifier = ExternalIdentifier {
                module: module.to_owned(),
                name: name.to_owned(),
            };
            if loaded.contains(&identifier)
                || Self::REFLECTION_MODELS.contains(&model)
                || environment.registry().model(model).is_err()
            {
                continue;
            }
            let shared =
                Self::has_other_identifiers(environment, model, record_id, id, &dropped).await?;
            if shared || !Self::exists(environment, model, record_id).await? {
                dropped.insert(id);
                continue;
            }
            match Self::remove(environment, model, record_id).await? {
                Ok(()) => {
                    dropped.insert(id);
                    report.orphans_removed.push(identifier.to_string());
                }
                Err(reason) => report.orphans_kept.push((identifier.to_string(), reason)),
            }
        }
        if !dropped.is_empty() {
            environment
                .browse(
                    ExternalIdentifierStore::MODEL,
                    dropped.into_iter().collect(),
                )
                .unlink(environment)
                .await?;
        }
        Ok(())
    }

    async fn has_other_identifiers(
        environment: &mut Environment,
        model: &str,
        record_id: i64,
        identifier_id: i64,
        dropped: &BTreeSet<i64>,
    ) -> Result<bool, LoaderError> {
        let excluded: Vec<i64> = dropped.iter().copied().chain([identifier_id]).collect();
        let domain = Domain::condition("model", DomainOperator::Equal, json!(model))
            .and(Domain::condition(
                "res_id",
                DomainOperator::Equal,
                json!(record_id),
            ))
            .and(Domain::condition(
                "id",
                DomainOperator::NotIn,
                json!(excluded),
            ));
        Ok(environment
            .search_count(ExternalIdentifierStore::MODEL, &domain)
            .await?
            > 0)
    }

    async fn exists(
        environment: &mut Environment,
        model: &str,
        record_id: i64,
    ) -> Result<bool, LoaderError> {
        let domain = Domain::condition("id", DomainOperator::Equal, json!(record_id));
        Ok(environment
            .search_count_with(model, &domain, &SearchOptions::new().include_archived())
            .await?
            > 0)
    }

    /// Deletes the record inside a savepoint; a refused deletion is rolled
    /// back to it and returned as the reason.
    async fn remove(
        environment: &mut Environment,
        model: &str,
        record_id: i64,
    ) -> Result<Result<(), String>, LoaderError> {
        Self::savepoint(environment, "SAVEPOINT").await?;
        let deleted = environment
            .as_superuser(async |environment| {
                environment
                    .browse(model, vec![record_id])
                    .unlink(environment)
                    .await
            })
            .await;
        match deleted {
            Ok(()) => {
                Self::savepoint(environment, "RELEASE SAVEPOINT").await?;
                Ok(Ok(()))
            }
            Err(error) => {
                Self::savepoint(environment, "ROLLBACK TO SAVEPOINT").await?;
                Ok(Err(error.to_string()))
            }
        }
    }

    async fn savepoint(environment: &mut Environment, command: &str) -> Result<(), LoaderError> {
        environment
            .execute(SqlStatement::new(
                format!("{command} {}", SqlIdentifier::quote(Self::SAVEPOINT)?),
                SqlParameters::new(),
            ))
            .await?;
        Ok(())
    }
}
