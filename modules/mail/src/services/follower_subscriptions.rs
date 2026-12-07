use std::collections::BTreeSet;

use crisol_core::{DomainParser, FieldValues, Value};
use crisol_orm::{Environment, Operation, OrmError, RecordSet, SearchOptions};
use serde_json::{Value as Json, json};

use super::CurrentPartner;

/// Who follows a record and what they follow (Odoo's `message_subscribe`,
/// `message_unsubscribe` and `_insert_followers`), written as the superuser
/// once the caller's rights are checked.
pub struct FollowerSubscriptions;

impl FollowerSubscriptions {
    pub const MODEL: &'static str = "mail.followers";
    pub const SUBTYPE_MODEL: &'static str = "mail.message.subtype";

    /// Makes the partners follow the records: with the given subtypes, or
    /// the default ones of the model for new followers (existing followers
    /// then keep theirs).
    pub async fn subscribe(
        environment: &mut Environment,
        model: &str,
        res_ids: &[i64],
        partner_ids: &[i64],
        subtype_ids: Option<&[i64]>,
    ) -> Result<(), OrmError> {
        if res_ids.is_empty() || partner_ids.is_empty() {
            return Ok(());
        }

        environment
            .as_superuser(async |environment| {
                Self::subscribe_as_superuser(environment, model, res_ids, partner_ids, subtype_ids)
                    .await
            })
            .await
    }

    async fn subscribe_as_superuser(
        environment: &mut Environment,
        model: &str,
        res_ids: &[i64],
        partner_ids: &[i64],
        subtype_ids: Option<&[i64]>,
    ) -> Result<(), OrmError> {
        let existing = Self::followers(environment, model, res_ids, Some(partner_ids)).await?;
        let known: BTreeSet<(i64, i64)> = existing
            .iter()
            .map(|(_, res_id, partner_id)| (*res_id, *partner_id))
            .collect();
        let subtypes = match subtype_ids {
            Some(ids) => ids.to_vec(),
            None => Self::default_subtypes(environment, model).await?,
        };
        let mut created = Vec::new();
        for res_id in res_ids {
            for partner_id in partner_ids {
                if !known.contains(&(*res_id, *partner_id)) {
                    created.push(
                        FieldValues::new()
                            .with("res_model", model)
                            .with("res_id", *res_id)
                            .with("partner_id", *partner_id)
                            .with("subtype_ids", Value::Ids(subtypes.clone())),
                    );
                }
            }
        }
        if !created.is_empty() {
            environment.create(Self::MODEL, created).await?;
        }
        if subtype_ids.is_some() && !existing.is_empty() {
            let ids = existing.iter().map(|(id, _, _)| *id).collect();
            environment
                .browse(Self::MODEL, ids)
                .write(
                    environment,
                    FieldValues::new().with("subtype_ids", Value::Ids(subtypes)),
                )
                .await?;
        }
        Ok(())
    }

    pub async fn unsubscribe(
        environment: &mut Environment,
        model: &str,
        res_ids: &[i64],
        partner_ids: &[i64],
    ) -> Result<(), OrmError> {
        environment
            .as_superuser(async |environment| {
                let existing =
                    Self::followers(environment, model, res_ids, Some(partner_ids)).await?;
                let ids = existing.iter().map(|(id, _, _)| *id).collect();
                environment
                    .browse(Self::MODEL, ids)
                    .unlink(environment)
                    .await
            })
            .await
    }

    /// `(follower id, res_id, partner id)` of the records' followers.
    pub async fn followers(
        environment: &mut Environment,
        model: &str,
        res_ids: &[i64],
        partner_ids: Option<&[i64]>,
    ) -> Result<Vec<(i64, i64, i64)>, OrmError> {
        let mut conditions = vec![
            json!(["res_model", "=", model]),
            json!(["res_id", "in", res_ids]),
        ];
        if let Some(partner_ids) = partner_ids {
            conditions.push(json!(["partner_id", "in", partner_ids]));
        }
        let domain = DomainParser::parse(&Json::Array(conditions))?;
        let rows = environment
            .search_read(
                Self::MODEL,
                &domain,
                &["id", "res_id", "partner_id"],
                &SearchOptions::new(),
            )
            .await?;
        Ok(rows
            .iter()
            .filter_map(|row| {
                Some((
                    row.get("id").and_then(Value::as_integer)?,
                    row.get("res_id").and_then(Value::as_integer)?,
                    row.get("partner_id").and_then(Value::as_integer)?,
                ))
            })
            .collect())
    }

    /// The subtypes followed by default on the model: `default`, for every
    /// model or this one (Odoo's `_get_auto_subscription_subtypes`).
    pub async fn default_subtypes(
        environment: &mut Environment,
        model: &str,
    ) -> Result<Vec<i64>, OrmError> {
        let domain = DomainParser::parse(&json!([
            ["default", "=", true],
            "|",
            ["res_model", "=", false],
            ["res_model", "=", model]
        ]))?;
        Ok(environment
            .search(Self::SUBTYPE_MODEL, &domain, &SearchOptions::new())
            .await?
            .ids()
            .to_vec())
    }

    /// `message_subscribe` from the API: the user follows the records
    /// (read access, checked by the method's exposure), or adds others,
    /// which needs write access as in Odoo.
    pub async fn subscribe_from_request(
        environment: &mut Environment,
        records: &RecordSet,
        arguments: &Json,
    ) -> Result<(), OrmError> {
        let partner_ids = Self::requested_partners(environment, records, arguments).await?;
        let subtype_ids: Option<Vec<i64>> = arguments
            .get("subtype_ids")
            .and_then(Json::as_array)
            .map(|values| values.iter().filter_map(Json::as_i64).collect());
        Self::subscribe(
            environment,
            records.model(),
            records.ids(),
            &partner_ids,
            subtype_ids.as_deref(),
        )
        .await
    }

    pub async fn unsubscribe_from_request(
        environment: &mut Environment,
        records: &RecordSet,
        arguments: &Json,
    ) -> Result<(), OrmError> {
        let partner_ids = Self::requested_partners(environment, records, arguments).await?;
        Self::unsubscribe(environment, records.model(), records.ids(), &partner_ids).await
    }

    /// The partners of the request (the user's own without any), after
    /// checking write access when they are not only the user.
    async fn requested_partners(
        environment: &mut Environment,
        records: &RecordSet,
        arguments: &Json,
    ) -> Result<Vec<i64>, OrmError> {
        let own = CurrentPartner::of(environment).await?;
        let requested: Vec<i64> = arguments
            .get("partner_ids")
            .and_then(Json::as_array)
            .map(|values| values.iter().filter_map(Json::as_i64).collect())
            .unwrap_or_default();
        let partner_ids = if requested.is_empty() {
            own.into_iter().collect()
        } else {
            requested
        };
        if partner_ids
            .iter()
            .any(|partner_id| Some(*partner_id) != own)
        {
            environment
                .ensure_operation(records.model(), Operation::WRITE, records.ids())
                .await?;
        }
        Ok(partner_ids)
    }

    /// The subtypes a follower may choose on the record, with whether it
    /// follows each: `[{id, name, internal, followed}]`.
    pub async fn subtype_choices(
        environment: &mut Environment,
        records: &RecordSet,
        arguments: &Json,
    ) -> Result<Json, OrmError> {
        let follower_id = arguments
            .get("follower_id")
            .and_then(Json::as_i64)
            .unwrap_or_default();

        environment
            .as_superuser(async |environment| {
                Self::choices_as_superuser(environment, records, follower_id).await
            })
            .await
    }

    async fn choices_as_superuser(
        environment: &mut Environment,
        records: &RecordSet,
        follower_id: i64,
    ) -> Result<Json, OrmError> {
        let followers = environment
            .browse(Self::MODEL, vec![follower_id])
            .read(environment, &["res_model", "res_id", "subtype_ids"])
            .await?;
        let follower = followers.first().filter(|row| {
            row.get("res_model").and_then(Value::as_text) == Some(records.model())
                && row
                    .get("res_id")
                    .and_then(Value::as_integer)
                    .is_some_and(|res_id| records.ids().contains(&res_id))
        });
        let followed: Vec<i64> = match follower.and_then(|row| row.get("subtype_ids")) {
            Some(Value::Ids(ids)) => ids.clone(),
            _ => Vec::new(),
        };
        let domain = DomainParser::parse(&json!([
            ["hidden", "=", false],
            "|",
            ["res_model", "=", false],
            ["res_model", "=", records.model()]
        ]))?;
        let subtypes = environment
            .search_read(
                Self::SUBTYPE_MODEL,
                &domain,
                &["id", "name", "internal"],
                &SearchOptions::new(),
            )
            .await?;
        Ok(Json::Array(
            subtypes
                .iter()
                .map(|row| {
                    let id = row
                        .get("id")
                        .and_then(Value::as_integer)
                        .unwrap_or_default();
                    json!({
                        "id": id,
                        "name": row.get("name").map(Value::to_json),
                        "internal": row.get("internal").map(Value::to_json),
                        "followed": followed.contains(&id),
                    })
                })
                .collect(),
        ))
    }
}
