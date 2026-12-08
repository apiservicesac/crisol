use crisol_core::Domain;
use crisol_orm::Environment;
use serde_json::json;

use crate::{ExternalIdentifierStore, LoaderError, OrphanCleaner};

/// Deletes the reflection rows (`ir.model`, `ir.model.fields`,
/// `ir.model.fields.selection`) of the models, fields and options that left
/// the registry, with their external identifiers, as Odoo does when a
/// module stops declaring them; Technical ▸ Models then lists what exists.
/// Their tables and columns stay with their data. A row other records
/// still need (a `restrict` link) is kept and reported.
pub(crate) struct ReflectionCleaner;

impl ReflectionCleaner {
    /// Deletes the rows of `model` by id; answers the ids kept, with the reason.
    pub(crate) async fn remove(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
    ) -> Result<Vec<(i64, String)>, LoaderError> {
        let mut kept = Vec::new();
        let mut removed = Vec::new();
        for id in ids {
            match OrphanCleaner::remove(environment, model, *id).await? {
                Ok(()) => removed.push(*id),
                Err(reason) => kept.push((*id, reason)),
            }
        }
        if !removed.is_empty() {
            let identifiers =
                Domain::equal("model", json!(model)).and(Domain::is_in("res_id", json!(removed)));
            environment
                .as_superuser(async |environment| {
                    let rows = environment
                        .search(
                            ExternalIdentifierStore::MODEL,
                            &identifiers,
                            &Default::default(),
                        )
                        .await?;
                    rows.unlink(environment).await
                })
                .await?;
        }
        Ok(kept)
    }
}
