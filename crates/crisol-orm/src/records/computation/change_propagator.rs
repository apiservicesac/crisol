use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use crisol_core::BoxFuture;
use sqlx::Row;

use crate::records::{AggregateRefresher, ChangeOrigin, RelatedRefresher, SameRecordRecomputer};
use crate::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crate::{AggregateTrigger, Environment, ModelSchema, OrmError};

pub(crate) struct ChangePropagator;

impl ChangePropagator {
    pub(crate) fn propagate<'a>(
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
        changed: &'a BTreeSet<String>,
        previous_parents: HashMap<String, Vec<i64>>,
        origin: ChangeOrigin,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            let mut changed = Cow::Borrowed(changed);
            let registry = environment.registry().clone();
            for trigger in registry.related_triggers(model) {
                if trigger.hop == 0 && changed.contains(&trigger.watched_field) {
                    RelatedRefresher::refresh(environment, trigger, ids).await?;
                    changed.to_mut().insert(trigger.field.clone());
                }
            }
            if origin == ChangeOrigin::Write {
                let recomputed =
                    SameRecordRecomputer::recompute(environment, model, ids, &changed).await?;
                if !recomputed.is_empty() {
                    changed.to_mut().extend(recomputed);
                }
                Self::refresh_dependents(environment, model, ids, &changed).await?;
            }
            Self::refresh_aggregates(environment, model, ids, &changed, &previous_parents).await
        })
    }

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
                &parent_changed,
                HashMap::new(),
                ChangeOrigin::Write,
            )
            .await?;
        }
        Ok(())
    }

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
                    &BTreeSet::from([trigger.field.clone()]),
                    HashMap::new(),
                    ChangeOrigin::Write,
                )
                .await?;
            }
        }
        Ok(())
    }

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
        let id_column = SqlIdentifier::quote(ModelSchema::ID)?;
        let sql = format!(
            "SELECT DISTINCT {column} FROM {} WHERE {id_column} = ANY({placeholder}) AND {column} IS NOT NULL",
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
