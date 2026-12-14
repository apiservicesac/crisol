use std::collections::BTreeSet;

use crisol_core::{BoxFuture, FieldValues, Value};
use crisol_hooks::BusChannel;
use crisol_module_bus::services::{BusChannels, BusNotifier};
use crisol_orm::{Environment, ModelSchema, OrmError, RecordObserver};
use serde_json::{Value as Json, json};

use crate::models::{Activity, Follower, Message, Notification};

pub struct MailBusNotifications;

impl MailBusNotifications {
    pub const THREAD_UPDATED: &'static str = "mail.thread/updated";
    pub const INBOX_UPDATED: &'static str = "mail.inbox/updated";
    pub const ACTIVITIES_UPDATED: &'static str = "mail.activity/updated";
    const OBSERVED: [&'static str; 4] = [
        Message::NAME,
        Notification::NAME,
        Activity::NAME,
        Follower::NAME,
    ];

    fn document(model: &str, values: &FieldValues) -> Option<BusChannel> {
        let (model_field, id_field) = if model == Message::NAME {
            ("model", "res_id")
        } else {
            ("res_model", "res_id")
        };
        let document = values.get(model_field).and_then(Value::as_text)?;
        let res_id = values.get(id_field).and_then(Value::as_integer)?;
        Some(BusChannel::record(document, res_id))
    }

    fn notifications(model: &str, rows: &[&FieldValues]) -> Vec<(BusChannel, String, Json)> {
        let mut seen = BTreeSet::new();
        let mut notifications = Vec::new();
        for row in rows {
            let mut push = |channel: BusChannel, kind: &str, payload: Json| {
                if seen.insert((channel.to_string(), kind.to_owned())) {
                    notifications.push((channel, kind.to_owned(), payload));
                }
            };
            match model {
                Notification::NAME => {
                    if let Some(partner_id) = row.get("res_partner_id").and_then(Value::as_integer)
                    {
                        push(
                            BusChannels::partner(partner_id),
                            Self::INBOX_UPDATED,
                            json!({}),
                        );
                    }
                }
                Activity::NAME => {
                    if let Some(user_id) = row.get("user_id").and_then(Value::as_integer) {
                        push(
                            BusChannels::user(user_id),
                            Self::ACTIVITIES_UPDATED,
                            json!({}),
                        );
                    }
                    if let Some(channel) = Self::document(model, row) {
                        push(
                            channel,
                            Self::THREAD_UPDATED,
                            json!({ "part": "activities" }),
                        );
                    }
                }
                _ => {
                    if let Some(channel) = Self::document(model, row) {
                        let part = if model == Follower::NAME {
                            "followers"
                        } else {
                            "messages"
                        };
                        push(channel, Self::THREAD_UPDATED, json!({ "part": part }));
                    }
                }
            }
        }
        notifications
    }

    async fn announce(
        environment: &mut Environment,
        model: &str,
        rows: &[&FieldValues],
    ) -> Result<(), OrmError> {
        BusNotifier::send_many(environment, &Self::notifications(model, rows)).await
    }

    fn fields(model: &str) -> Vec<String> {
        match model {
            Notification::NAME => vec!["res_partner_id".to_owned()],
            Activity::NAME => vec![
                "res_model".to_owned(),
                "res_id".to_owned(),
                "user_id".to_owned(),
            ],
            Follower::NAME => vec!["res_model".to_owned(), "res_id".to_owned()],
            _ => vec!["model".to_owned(), "res_id".to_owned()],
        }
    }
}

impl RecordObserver for MailBusNotifications {
    fn observes(&self, schema: &ModelSchema) -> bool {
        Self::OBSERVED.contains(&schema.name())
    }

    fn previous_fields(&self, schema: &ModelSchema) -> Vec<String> {
        match schema.name() {
            Activity::NAME | Notification::NAME => Self::fields(schema.name()),
            _ => Vec::new(),
        }
    }

    fn created<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        _ids: &'a [i64],
        values: &'a [FieldValues],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            let rows: Vec<&FieldValues> = values.iter().collect();
            Self::announce(environment, model, &rows).await
        })
    }

    fn written<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        previous: &'a [FieldValues],
        values: &'a FieldValues,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            if model != Activity::NAME && model != Notification::NAME {
                return Ok(());
            }
            let mut rows: Vec<&FieldValues> = previous.iter().collect();
            rows.push(values);
            Self::announce(environment, model, &rows).await
        })
    }

    fn unlinking<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            if model != Activity::NAME && model != Follower::NAME {
                return Ok(());
            }
            let fields = Self::fields(model);
            let names: Vec<&str> = fields.iter().map(String::as_str).collect();
            let rows = environment
                .as_superuser(async |environment| {
                    environment
                        .browse(model, ids.to_vec())
                        .read(environment, &names)
                        .await
                })
                .await?;
            let rows: Vec<&FieldValues> = rows.iter().collect();
            Self::announce(environment, model, &rows).await
        })
    }
}
