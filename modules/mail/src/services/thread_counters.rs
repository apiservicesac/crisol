use std::collections::HashMap;

use crisol_core::{DomainParser, Value};
use crisol_orm::{ComputeArguments, Environment, OrmError, SearchOptions};
use serde_json::{Value as Json, json};

use super::{CurrentPartner, FollowerSubscriptions};

/// The computed fields of `mail.thread`: whether the user follows each
/// record and how many files are attached to it.
pub struct ThreadCounters;

impl ThreadCounters {
    pub const ATTACHMENT_MODEL: &'static str = "ir.attachment";

    pub async fn is_follower(
        environment: &mut Environment,
        model: &str,
        arguments: &Json,
    ) -> Result<Json, OrmError> {
        let ids = Self::ids(arguments);
        let Some(partner_id) = CurrentPartner::of(environment).await? else {
            return Ok(ComputeArguments::same_for_all(arguments, Json::Bool(false)));
        };
        let followers = environment
            .as_superuser(async |environment| {
                FollowerSubscriptions::followers(environment, model, &ids, Some(&[partner_id]))
                    .await
            })
            .await;
        let followed: Vec<i64> = followers?.iter().map(|(_, res_id, _)| *res_id).collect();
        Ok(Json::Array(
            ids.iter()
                .map(|id| Json::Bool(followed.contains(id)))
                .collect(),
        ))
    }

    pub async fn attachment_count(
        environment: &mut Environment,
        model: &str,
        arguments: &Json,
    ) -> Result<Json, OrmError> {
        let ids = Self::ids(arguments);
        let domain = DomainParser::parse(&json!([
            ["res_model", "=", model],
            ["res_id", "in", ids],
            ["res_field", "=", false]
        ]))?;
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        Self::ATTACHMENT_MODEL,
                        &domain,
                        &["res_id"],
                        &SearchOptions::new(),
                    )
                    .await
            })
            .await;
        let mut counts: HashMap<i64, i64> = HashMap::new();
        for row in rows? {
            if let Some(res_id) = row.get("res_id").and_then(Value::as_integer) {
                *counts.entry(res_id).or_default() += 1;
            }
        }
        Ok(Json::Array(
            ids.iter()
                .map(|id| Json::from(counts.get(id).copied().unwrap_or_default()))
                .collect(),
        ))
    }

    fn ids(arguments: &Json) -> Vec<i64> {
        ComputeArguments::records(arguments)
            .iter()
            .map(|record| record.get("id").and_then(Json::as_i64).unwrap_or_default())
            .collect()
    }
}
