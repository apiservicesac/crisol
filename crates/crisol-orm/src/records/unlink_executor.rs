use std::collections::{BTreeSet, HashMap};

use super::{ChangeOrigin, ChangePropagator};
use crate::access::{Operation, RecordGuard};
use crate::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crate::{Environment, FieldAttachments, OrmError};

/// Deletes records with one DELETE, then their attachments, and refreshes
/// the parents' aggregates.
pub(crate) struct UnlinkExecutor;

impl UnlinkExecutor {
    pub(crate) async fn unlink(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
    ) -> Result<(), OrmError> {
        if ids.is_empty() {
            return Ok(());
        }
        let rules = RecordGuard::rules(environment, model, &[Operation::UNLINK]).await?;
        RecordGuard::ensure(environment, model, ids, &rules).await?;
        let registry = environment.registry().clone();
        for observer in registry.record_observers(model) {
            observer.unlinking(environment, model, ids).await?;
        }
        let deleted = environment
            .as_superuser(async |environment| Self::unlink_unguarded(environment, model, ids).await)
            .await;
        deleted?;
        environment.records_changed(model).await
    }

    async fn unlink_unguarded(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
    ) -> Result<(), OrmError> {
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let mut previous_parents = HashMap::new();
        let mut changed = BTreeSet::new();
        for trigger in registry.aggregate_triggers(model) {
            let parents =
                ChangePropagator::current_parents(environment, model, &trigger.inverse_field, ids)
                    .await?;
            previous_parents.insert(trigger.inverse_field.clone(), parents);
            changed.insert(trigger.inverse_field.clone());
        }
        let mut parameters = SqlParameters::new();
        let placeholder = parameters.push_ids(ids);
        let sql = format!(
            "DELETE FROM {} WHERE \"id\" = ANY({placeholder})",
            SqlIdentifier::quote(&schema.table)?
        );
        environment
            .execute(SqlStatement::new(sql, parameters))
            .await?;
        FieldAttachments::delete_for_records(environment, model, ids).await?;
        ChangePropagator::propagate(
            environment,
            model,
            &[],
            changed,
            previous_parents,
            ChangeOrigin::Unlink,
        )
        .await
    }
}
