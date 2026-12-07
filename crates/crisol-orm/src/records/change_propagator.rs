use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::future::Future;
use std::pin::Pin;

use sqlx::Row;

use super::{AggregateRefresher, ChangeOrigin, RelatedRefresher, SameRecordRecomputer};
use crate::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crate::{AggregateTrigger, Environment, ModelSchema, OrmError};

/// After a change, recomputes what depends on it, explicitly and set-based:
/// stored related fields of the changed records, same-record fields (after a
/// create, those depending on `id` or on a stored related field, which only
/// get their values once the rows exist), stored
/// related fields of other records copying them, then the parents'
/// aggregates and whatever depends on those. Every step is declared in the
/// registry.
pub(crate) struct ChangePropagator;

impl ChangePropagator {
    /// `previous_parents`: parent ids per inverse field, read before the change
    /// (records moved to another parent, or deleted).
    pub(crate) fn propagate<'a>(
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
        changed: BTreeSet<String>,
        previous_parents: HashMap<String, Vec<i64>>,
        origin: ChangeOrigin,
    ) -> Pin<Box<dyn Future<Output = Result<(), OrmError>> + Send + 'a>> {
        Box::pin(async move {
            let mut changed = changed;
            let registry = environment.registry().clone();
            for trigger in registry.related_triggers(model) {
                if trigger.hop == 0 && changed.contains(&trigger.watched_field) {
                    RelatedRefresher::refresh(environment, trigger, ids).await?;
                    changed.insert(trigger.field.clone());
                }
            }
            if origin == ChangeOrigin::Write {
                changed.extend(
                    SameRecordRecomputer::recompute(environment, model, ids, &changed).await?,
                );
                Self::refresh_dependents(environment, model, ids, &changed).await?;
            }
            Self::refresh_aggregates(environment, model, ids, &changed, &previous_parents).await
        })
    }

    /// After a create: the stored related fields and the same-record
    /// fields depending on them or on `id` that could not be prepared
    /// before the INSERT (`prepared` lists those that were), then the
    /// parents' aggregates. When everything was prepared, no new row is
    /// written twice.
    pub(crate) async fn propagate_created(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        changed: BTreeSet<String>,
        prepared: &BTreeSet<String>,
    ) -> Result<(), OrmError> {
        let registry = environment.registry().clone();
        let mut refreshed = BTreeSet::new();
        for trigger in registry.related_triggers(model) {
            if trigger.hop == 0
                && changed.contains(&trigger.watched_field)
                && !prepared.contains(&trigger.field)
            {
                RelatedRefresher::refresh(environment, trigger, ids).await?;
                refreshed.insert(trigger.field.clone());
            }
        }
        if !prepared.contains(ModelSchema::ID) {
            refreshed.insert(ModelSchema::ID.to_owned());
        }
        SameRecordRecomputer::recompute(environment, model, ids, &refreshed).await?;
        Self::refresh_aggregates(environment, model, ids, &changed, &HashMap::new()).await
    }

    /// The aggregates of the parents of the records (and of their previous
    /// parents) that the changed fields affect, and what depends on them.
    async fn refresh_aggregates(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        changed: &BTreeSet<String>,
        previous_parents: &HashMap<String, Vec<i64>>,
    ) -> Result<(), OrmError> {
        let registry = environment.registry().clone();
        let mut groups: BTreeMap<(&str, &str), Vec<&AggregateTrigger>> = BTreeMap::new();
        for trigger in registry
            .aggregate_triggers(model)
            .iter()
            .filter(|trigger| trigger.is_affected_by(changed))
        {
            groups
                .entry((&trigger.parent_model, &trigger.inverse_field))
                .or_default()
                .push(trigger);
        }
        for ((parent_model, inverse_field), triggers) in groups {
            let mut parents: BTreeSet<i64> =
                Self::current_parents(environment, model, inverse_field, ids)
                    .await?
                    .into_iter()
                    .collect();
            parents.extend(
                previous_parents
                    .get(inverse_field)
                    .into_iter()
                    .flatten()
                    .copied(),
            );
            let parents: Vec<i64> = parents.into_iter().collect();
            AggregateRefresher::refresh(environment, &triggers, &parents).await?;
            let parent_changed = triggers
                .iter()
                .map(|trigger| trigger.parent_field.clone())
                .collect();
            Self::propagate(
                environment,
                parent_model,
                &parents,
                parent_changed,
                HashMap::new(),
                ChangeOrigin::Write,
            )
            .await?;
        }
        Ok(())
    }

    /// Stored related fields of other records that copy a changed field of
    /// these records: refreshed, then propagated from the records that changed.
    async fn refresh_dependents(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        changed: &BTreeSet<String>,
    ) -> Result<(), OrmError> {
        let registry = environment.registry().clone();
        for trigger in registry.related_triggers(model) {
            if trigger.hop == 0 || !changed.contains(&trigger.watched_field) {
                continue;
            }
            let refreshed = RelatedRefresher::refresh(environment, trigger, ids).await?;
            if !refreshed.is_empty() {
                Self::propagate(
                    environment,
                    &trigger.model,
                    &refreshed,
                    BTreeSet::from([trigger.field.clone()]),
                    HashMap::new(),
                    ChangeOrigin::Write,
                )
                .await?;
            }
        }
        Ok(())
    }

    /// Distinct values of a many2one column for the given records.
    pub(crate) async fn current_parents(
        environment: &mut Environment,
        model: &str,
        inverse_field: &str,
        ids: &[i64],
    ) -> Result<Vec<i64>, OrmError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let column = SqlIdentifier::quote(inverse_field)?;
        let mut parameters = SqlParameters::new();
        let placeholder = parameters.push_ids(ids);
        let sql = format!(
            "SELECT DISTINCT {column} FROM {} WHERE \"id\" = ANY({placeholder}) AND {column} IS NOT NULL",
            SqlIdentifier::quote(&schema.table)?
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        rows.iter()
            .map(|row| row.try_get::<i64, _>(0).map_err(OrmError::from))
            .collect()
    }
}
