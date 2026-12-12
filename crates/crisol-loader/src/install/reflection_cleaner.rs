use crisol_core::Domain;
use crisol_orm::{Environment, ExternalIdentifierRecord};
use serde_json::json;

use crate::{LoaderError, OrphanCleaner};

pub(crate) struct ReflectionCleaner;

impl ReflectionCleaner {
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
                            ExternalIdentifierRecord::NAME,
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
