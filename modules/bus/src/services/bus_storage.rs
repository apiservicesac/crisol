use crisol_core::{BoxFuture, Domain, Order, Value};
use crisol_hooks::{BusBackend, BusRecord};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::{Value as Json, json};

use super::BusChannels;
use crate::models::Bus;

pub struct BusStorage;

impl BusStorage {
    const PARTNER_FIELD: &'static str = "partner_id";

    fn record(row: &crisol_core::FieldValues) -> Option<BusRecord> {
        Some(BusRecord {
            id: row.get("id").and_then(Value::as_integer)?,
            channel: row.get("channel").and_then(Value::as_text)?.to_owned(),
            message: serde_json::from_str::<Json>(row.get("message").and_then(Value::as_text)?)
                .ok()?,
        })
    }
}

impl BusBackend for BusStorage {
    fn personal_channels<'a>(
        &'a self,
        environment: &'a mut Environment,
        user_id: i64,
    ) -> BoxFuture<'a, Result<Vec<String>, OrmError>> {
        Box::pin(async move {
            let rows = environment
                .as_superuser(async |environment| {
                    environment
                        .browse(BusChannels::USER_MODEL, vec![user_id])
                        .read(environment, &[Self::PARTNER_FIELD])
                        .await
                })
                .await?;
            let mut channels = vec![BusChannels::user(user_id).to_string()];
            if let Some(partner_id) = rows
                .first()
                .and_then(|row| row.get(Self::PARTNER_FIELD))
                .and_then(Value::as_integer)
            {
                channels.push(BusChannels::partner(partner_id).to_string());
            }
            Ok(channels)
        })
    }

    fn records_after<'a>(
        &'a self,
        environment: &'a mut Environment,
        after: i64,
        channels: Option<&'a [String]>,
        limit: i64,
    ) -> BoxFuture<'a, Result<Vec<BusRecord>, OrmError>> {
        Box::pin(async move {
            let mut domain =
                Domain::condition("id", crisol_core::DomainOperator::Greater, json!(after));
            if let Some(channels) = channels {
                domain = domain.and(Domain::is_in("channel", json!(channels)));
            }
            let rows = environment
                .as_superuser(async |environment| {
                    environment
                        .search_read(
                            Bus::NAME,
                            &domain,
                            &["id", "channel", "message"],
                            &SearchOptions::new().order(Order::by("id")).limit(limit),
                        )
                        .await
                })
                .await?;
            Ok(rows.iter().filter_map(Self::record).collect())
        })
    }

    fn last_id<'a>(
        &'a self,
        environment: &'a mut Environment,
    ) -> BoxFuture<'a, Result<i64, OrmError>> {
        Box::pin(async move {
            let rows = environment
                .as_superuser(async |environment| {
                    environment
                        .search_read(
                            Bus::NAME,
                            &Domain::all(),
                            &["id"],
                            &SearchOptions::new()
                                .order(Order::by_descending("id"))
                                .limit(1),
                        )
                        .await
                })
                .await?;
            Ok(rows
                .first()
                .and_then(|row| row.get("id"))
                .and_then(Value::as_integer)
                .unwrap_or_default())
        })
    }
}
