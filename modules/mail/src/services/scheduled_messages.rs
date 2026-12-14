use chrono::{DateTime, Utc};
use crisol_core::{Domain, FieldValues, Order, Value};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::json;

use super::{MessagePoster, PostedMessage};
use crate::models::ScheduledMessage;

pub struct ScheduledMessages;

impl ScheduledMessages {
    pub const BATCH_SIZE: i64 = 500;
    const FIELDS: [&'static str; 9] = [
        "subject",
        "body",
        "model",
        "res_id",
        "author_id",
        "partner_ids",
        "attachment_ids",
        "email_cc",
        "is_note",
    ];

    pub async fn schedule(
        environment: &mut Environment,
        model: &str,
        res_ids: &[i64],
        posted: &PostedMessage,
        scheduled_date: DateTime<Utc>,
    ) -> Result<Vec<i64>, OrmError> {
        let rows = res_ids
            .iter()
            .map(|res_id| {
                let mut values = FieldValues::new()
                    .with("model", model)
                    .with("res_id", *res_id)
                    .with("body", posted.body.as_str())
                    .with("is_note", posted.is_note())
                    .with("partner_ids", Value::Ids(posted.partner_ids.clone()))
                    .with("attachment_ids", Value::Ids(posted.attachment_ids.clone()))
                    .with("scheduled_date", Value::DateTime(scheduled_date));
                if let Some(author_id) = posted.author_id {
                    values.insert("author_id", Value::Integer(author_id));
                }
                if let Some(subject) = &posted.subject {
                    values.insert("subject", Value::Text(subject.clone()));
                }
                if let Some(email_cc) = &posted.email_cc {
                    values.insert("email_cc", Value::Text(email_cc.clone()));
                }
                values
            })
            .collect();
        Ok(environment
            .create(ScheduledMessage::NAME, rows)
            .await?
            .ids()
            .to_vec())
    }

    pub async fn post_due(environment: &mut Environment) -> Result<usize, OrmError> {
        let due = environment
            .as_superuser(async |environment| {
                environment
                    .search(
                        ScheduledMessage::NAME,
                        &Domain::until("scheduled_date", Utc::now()),
                        &SearchOptions::new()
                            .order(Order::by("scheduled_date").then_by("id"))
                            .limit(Self::BATCH_SIZE),
                    )
                    .await
            })
            .await?;
        let ids = due.ids().to_vec();
        Self::post(environment, &ids).await?;
        Ok(ids.len())
    }

    pub async fn post(environment: &mut Environment, ids: &[i64]) -> Result<(), OrmError> {
        let rows = environment
            .browse(ScheduledMessage::NAME, ids.to_vec())
            .read(environment, &Self::FIELDS)
            .await?;
        environment
            .as_superuser(async |environment| {
                for row in &rows {
                    let text =
                        |name: &str| row.get(name).and_then(Value::as_text).map(str::to_owned);
                    let ids = |name: &str| match row.get(name) {
                        Some(Value::Ids(ids)) => ids.clone(),
                        _ => Vec::new(),
                    };
                    let body = text("body").unwrap_or_default();
                    let mut posted = if row.get("is_note") == Some(&Value::Boolean(true)) {
                        PostedMessage::note(&body)
                    } else {
                        PostedMessage::new(&body, PostedMessage::DISCUSSION_SUBTYPE)
                            .partners(ids("partner_ids"))
                    }
                    .email_cc(text("email_cc"))
                    .author(row.get("author_id").and_then(Value::as_integer));
                    posted.subject = text("subject");
                    posted.attachment_ids = ids("attachment_ids");
                    let model = text("model").unwrap_or_default();
                    let res_id = row
                        .get("res_id")
                        .and_then(Value::as_integer)
                        .unwrap_or_default();
                    MessagePoster::post(environment, &model, res_id, &posted).await?;
                }
                environment
                    .browse(ScheduledMessage::NAME, ids.to_vec())
                    .unlink(environment)
                    .await
            })
            .await
    }

    pub async fn of_record(
        environment: &mut Environment,
        model: &str,
        res_id: i64,
    ) -> Result<Vec<serde_json::Value>, OrmError> {
        let rows = environment
            .search_read(
                ScheduledMessage::NAME,
                &Domain::equal("model", json!(model)).and(Domain::equal("res_id", json!(res_id))),
                &[
                    "subject",
                    "body",
                    "author_id",
                    "scheduled_date",
                    "is_note",
                    "email_cc",
                ],
                &SearchOptions::new().order(Order::by("scheduled_date").then_by("id")),
            )
            .await?;
        let author_ids: Vec<i64> = rows
            .iter()
            .filter_map(|row| row.get("author_id").and_then(Value::as_integer))
            .collect();
        let names = environment
            .display_names(crisol_module_base::models::Partner::NAME, &author_ids)
            .await?;
        Ok(rows
            .iter()
            .map(|row| {
                let author = row.get("author_id").and_then(Value::as_integer);
                json!({
                    "id": row.get("id").map(Value::to_json),
                    "subject": row.get("subject").map(Value::to_json),
                    "body": row.get("body").map(Value::to_json),
                    "author_id": author.map(|id| json!([id, names.get(&id).cloned().unwrap_or_default()])),
                    "scheduled_date": row.get("scheduled_date").map(Value::to_json),
                    "is_note": row.get("is_note").map(Value::to_json),
                    "email_cc": row.get("email_cc").map(Value::to_json),
                })
            })
            .collect())
    }
}
