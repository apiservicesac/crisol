use crisol_core::{FieldValues, Value};
use crisol_orm::{Environment, OrmError, RecordSet};

use crate::models::Digest;

pub struct DigestSubscriptions;

impl DigestSubscriptions {
    pub const ACTIVATED: &'static str = "activated";
    pub const DEACTIVATED: &'static str = "deactivated";

    pub async fn subscribe(
        environment: &mut Environment,
        records: &RecordSet,
    ) -> Result<(), OrmError> {
        Self::change(environment, records, true).await
    }

    pub async fn unsubscribe(
        environment: &mut Environment,
        records: &RecordSet,
    ) -> Result<(), OrmError> {
        Self::change(environment, records, false).await
    }

    pub async fn remove_user(
        environment: &mut Environment,
        digest: i64,
        user: i64,
    ) -> Result<(), OrmError> {
        environment
            .as_superuser(async |environment| {
                let rows = environment
                    .browse(Digest::NAME, vec![digest])
                    .read(environment, &["user_ids"])
                    .await?;
                let mut users = match rows.first().and_then(|row| row.get("user_ids")) {
                    Some(Value::Ids(ids)) => ids.clone(),
                    _ => return Ok(()),
                };
                users.retain(|id| *id != user);
                environment
                    .browse(Digest::NAME, vec![digest])
                    .write(
                        environment,
                        FieldValues::new().with("user_ids", Value::Ids(users)),
                    )
                    .await
            })
            .await
    }

    pub async fn toggle(
        environment: &mut Environment,
        records: &RecordSet,
    ) -> Result<(), OrmError> {
        for row in records.read(environment, &["state"]).await? {
            let id = row
                .get("id")
                .and_then(Value::as_integer)
                .unwrap_or_default();
            let next = if row.get("state").and_then(Value::as_text) == Some(Self::ACTIVATED) {
                Self::DEACTIVATED
            } else {
                Self::ACTIVATED
            };
            environment
                .as_superuser(async |environment| {
                    environment
                        .browse(Digest::NAME, vec![id])
                        .write(environment, FieldValues::new().with("state", next))
                        .await
                })
                .await?;
        }
        Ok(())
    }

    async fn change(
        environment: &mut Environment,
        records: &RecordSet,
        subscribed: bool,
    ) -> Result<(), OrmError> {
        let user = environment.context().user_id().unwrap_or_default();
        records.read(environment, &["id"]).await?;
        for digest in records.ids().to_vec() {
            if subscribed {
                environment
                    .as_superuser(async |environment| {
                        let rows = environment
                            .browse(Digest::NAME, vec![digest])
                            .read(environment, &["user_ids"])
                            .await?;
                        let mut users = match rows.first().and_then(|row| row.get("user_ids")) {
                            Some(Value::Ids(ids)) => ids.clone(),
                            _ => Vec::new(),
                        };
                        if !users.contains(&user) {
                            users.push(user);
                        }
                        environment
                            .browse(Digest::NAME, vec![digest])
                            .write(
                                environment,
                                FieldValues::new().with("user_ids", Value::Ids(users)),
                            )
                            .await
                    })
                    .await?;
            } else {
                Self::remove_user(environment, digest, user).await?;
            }
        }
        Ok(())
    }
}
