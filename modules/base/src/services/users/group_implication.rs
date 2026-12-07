use std::collections::BTreeSet;

use crisol_core::{Domain, DomainOperator, FieldValues, Value};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::json;

use crate::models::Group;

/// Groups implying other groups (Odoo's `_apply_group` and `_remove_group`),
/// as the superuser: what `group_*` settings switch on and off.
pub struct GroupImplication;

impl GroupImplication {
    /// The groups and every group they imply, transitively.
    pub async fn all_implied(
        environment: &mut Environment,
        group_ids: &[i64],
    ) -> Result<BTreeSet<i64>, OrmError> {
        let mut found: BTreeSet<i64> = group_ids.iter().copied().collect();
        let mut pending: Vec<i64> = group_ids.to_vec();
        while !pending.is_empty() {
            let implied = Self::implied_ids(environment, &pending).await?;
            pending = implied
                .into_iter()
                .flat_map(|(_, ids)| ids)
                .filter(|id| found.insert(*id))
                .collect();
        }
        Ok(found)
    }

    /// The group and every group implying it, transitively: a user has
    /// the group when one of their groups is among these. One search per
    /// level of implication, whatever the number of users checked.
    pub async fn implying(
        environment: &mut Environment,
        group_id: i64,
    ) -> Result<BTreeSet<i64>, OrmError> {
        let mut found = BTreeSet::from([group_id]);
        let mut pending = vec![group_id];
        while !pending.is_empty() {
            let domain = Domain::condition("implied_ids", DomainOperator::In, json!(pending));
            let implying = environment
                .as_superuser(async |environment| {
                    environment
                        .search(Group::NAME, &domain, &SearchOptions::new())
                        .await
                })
                .await;
            pending = implying?
                .ids()
                .iter()
                .copied()
                .filter(|id| found.insert(*id))
                .collect();
        }
        Ok(found)
    }

    /// Makes every group that does not imply `implied_id` yet imply it.
    pub async fn apply(
        environment: &mut Environment,
        group_ids: &[i64],
        implied_id: i64,
    ) -> Result<(), OrmError> {
        for group_id in group_ids {
            if Self::all_implied(environment, &[*group_id])
                .await?
                .contains(&implied_id)
            {
                continue;
            }
            let mut implied = Self::implied_ids(environment, &[*group_id])
                .await?
                .remove(0)
                .1;
            implied.push(implied_id);
            Self::write_implied(environment, *group_id, implied).await?;
        }
        Ok(())
    }

    /// Removes `implied_id` from the groups implied by the groups (themselves
    /// included) that imply it directly.
    pub async fn remove(
        environment: &mut Environment,
        group_ids: &[i64],
        implied_id: i64,
    ) -> Result<(), OrmError> {
        let candidates: Vec<i64> = Self::all_implied(environment, group_ids)
            .await?
            .into_iter()
            .collect();
        for (group_id, implied) in Self::implied_ids(environment, &candidates).await? {
            if implied.contains(&implied_id) {
                let kept = implied.into_iter().filter(|id| *id != implied_id).collect();
                Self::write_implied(environment, group_id, kept).await?;
            }
        }
        Ok(())
    }

    async fn implied_ids(
        environment: &mut Environment,
        group_ids: &[i64],
    ) -> Result<Vec<(i64, Vec<i64>)>, OrmError> {
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Group::NAME, group_ids.to_vec())
                    .read(environment, &["implied_ids"])
                    .await
            })
            .await;
        Ok(rows?
            .iter()
            .filter_map(|row| {
                let id = row.get("id").and_then(Value::as_integer)?;
                let implied = match row.get("implied_ids") {
                    Some(Value::Ids(ids)) => ids.clone(),
                    _ => Vec::new(),
                };
                Some((id, implied))
            })
            .collect())
    }

    async fn write_implied(
        environment: &mut Environment,
        group_id: i64,
        implied: Vec<i64>,
    ) -> Result<(), OrmError> {
        environment
            .as_superuser(async |environment| {
                environment
                    .browse(Group::NAME, vec![group_id])
                    .write(
                        environment,
                        FieldValues::new().with("implied_ids", Value::Ids(implied)),
                    )
                    .await
            })
            .await
    }
}
