use std::collections::BTreeSet;

use crisol_core::{Domain, DomainOperator, Order};
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, ExternalIdentifierRecord, ExternalIdentifierStore, SearchOptions};
use serde_json::json;

use crate::{
    InstallReport, LoadedIdentifiers, LoaderError, ReflectedField, ReflectedModel,
    ReflectedSelection,
};

pub struct OrphanCleaner;

impl OrphanCleaner {
    pub(crate) const REFLECTION_MODELS: [&'static str; 3] = [
        ReflectedModel::NAME,
        ReflectedField::NAME,
        ReflectedSelection::NAME,
    ];
    const SAVEPOINT: &'static str = "crisol_orphan_cleanup";

    pub async fn clean(
        environment: &mut Environment,
        modules: &[String],
        loaded: &LoadedIdentifiers,
        report: &mut InstallReport,
    ) -> Result<(), LoaderError> {
        let domain = Domain::is_in("module", json!(modules)).and(Domain::condition(
            "noupdate",
            DomainOperator::NotEqual,
            json!(true),
        ));
        Self::remove_unloaded(environment, &domain, loaded, report).await
    }

    pub async fn remove_module_data(
        environment: &mut Environment,
        modules: &[String],
        report: &mut InstallReport,
    ) -> Result<(), LoaderError> {
        let domain = Domain::is_in("module", json!(modules));
        Self::remove_unloaded(environment, &domain, &LoadedIdentifiers::new(), report).await
    }

    async fn remove_unloaded(
        environment: &mut Environment,
        domain: &Domain,
        loaded: &LoadedIdentifiers,
        report: &mut InstallReport,
    ) -> Result<(), LoaderError> {
        let options = SearchOptions::new().order(Order::by_descending("id"));
        let records = ExternalIdentifierStore::search(environment, domain, &options).await?;
        let mut dropped = BTreeSet::new();
        for record in records {
            let identifier = record.identifier();
            let (id, model, record_id) = (record.id, record.model.as_str(), record.res_id);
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
                    ExternalIdentifierRecord::NAME,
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
        let domain = Domain::equal("model", json!(model))
            .and(Domain::equal("res_id", json!(record_id)))
            .and(Domain::condition(
                "id",
                DomainOperator::NotIn,
                json!(excluded),
            ));
        Ok(environment
            .search_count(
                ExternalIdentifierRecord::NAME,
                &domain,
                &SearchOptions::new(),
            )
            .await?
            > 0)
    }

    async fn exists(
        environment: &mut Environment,
        model: &str,
        record_id: i64,
    ) -> Result<bool, LoaderError> {
        let domain = Domain::equal("id", json!(record_id));
        Ok(environment
            .search_count(model, &domain, &SearchOptions::new().include_archived())
            .await?
            > 0)
    }

    pub(crate) async fn remove(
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
