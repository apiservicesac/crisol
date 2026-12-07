use std::collections::HashMap;

use crisol_core::{DomainParser, FieldValues, Value};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::{Value as Json, json};

use super::CurrentPartner;

/// The user's inbox (Odoo's Discuss Inbox, as a plain list): their inbox
/// notifications newest first with the message, its author and record,
/// and how many are unread, for the systray counter and the Inbox page.
pub struct InboxFeed;

impl InboxFeed {
    pub const NOTIFICATION_MODEL: &'static str = "mail.notification";
    pub const MESSAGE_MODEL: &'static str = "mail.message";
    pub const PARTNER_MODEL: &'static str = "res.partner";
    pub const DEFAULT_LIMIT: i64 = 50;

    /// `{"limit": 50, "unread_only": false}` →
    /// `{"unread": n, "notifications": [..]}`.
    pub async fn of(environment: &mut Environment, arguments: &Json) -> Result<Json, OrmError> {
        let Some(partner_id) = CurrentPartner::of(environment).await? else {
            return Ok(json!({"unread": 0, "notifications": []}));
        };
        let limit = arguments
            .get("limit")
            .and_then(Json::as_i64)
            .unwrap_or(Self::DEFAULT_LIMIT);
        let unread_only = arguments.get("unread_only").and_then(Json::as_bool) == Some(true);
        let mut conditions = vec![
            json!(["res_partner_id", "=", partner_id]),
            json!(["notification_type", "=", "inbox"]),
        ];
        let unread_domain = DomainParser::parse(&Json::Array(
            conditions
                .iter()
                .cloned()
                .chain([json!(["is_read", "=", false])])
                .collect(),
        ))?;
        if unread_only {
            conditions.push(json!(["is_read", "=", false]));
        }
        let domain = DomainParser::parse(&Json::Array(conditions))?;
        environment.enter_sudo();
        let feed = async {
            let unread = environment
                .search_count(Self::NOTIFICATION_MODEL, &unread_domain)
                .await?;
            let notifications = environment
                .search_read(
                    Self::NOTIFICATION_MODEL,
                    &domain,
                    &["id", "is_read", "mail_message_id"],
                    &SearchOptions::new().order("id desc").limit(limit),
                )
                .await?;
            let messages = Self::messages(environment, &notifications).await?;
            Ok::<Json, OrmError>(json!({
                "unread": unread,
                "notifications": notifications
                    .iter()
                    .filter_map(|notification| {
                        let message_id = notification.get("mail_message_id").and_then(Value::as_integer)?;
                        let mut entry = messages.get(&message_id)?.clone();
                        entry["id"] = notification.get("id").map(Value::to_json).unwrap_or(Json::Null);
                        entry["is_read"] = notification.get("is_read").map(Value::to_json).unwrap_or(Json::Bool(false));
                        entry["message_id"] = json!(message_id);
                        Some(entry)
                    })
                    .collect::<Vec<_>>(),
            }))
        }
        .await;
        environment.leave_sudo();
        feed
    }

    async fn messages(
        environment: &mut Environment,
        notifications: &[FieldValues],
    ) -> Result<HashMap<i64, Json>, OrmError> {
        let ids: Vec<i64> = notifications
            .iter()
            .filter_map(|row| row.get("mail_message_id").and_then(Value::as_integer))
            .collect();
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        let rows = environment
            .browse(Self::MESSAGE_MODEL, ids)
            .read(
                environment,
                &[
                    "id",
                    "date",
                    "body",
                    "preview",
                    "author_id",
                    "model",
                    "res_id",
                    "record_name",
                    "message_type",
                ],
            )
            .await?;
        let author_ids: Vec<i64> = rows
            .iter()
            .filter_map(|row| row.get("author_id").and_then(Value::as_integer))
            .collect();
        let authors = environment
            .display_names(Self::PARTNER_MODEL, &author_ids)
            .await?;
        let json = |value: Option<&Value>| match value {
            None | Some(Value::Null) => Json::Bool(false),
            Some(value) => value.to_json(),
        };
        Ok(rows
            .iter()
            .filter_map(|row| {
                let id = row.get("id").and_then(Value::as_integer)?;
                let author = row.get("author_id").and_then(Value::as_integer).map_or(
                    Json::Bool(false),
                    |author_id| {
                        json!([
                            author_id,
                            authors.get(&author_id).cloned().unwrap_or_default()
                        ])
                    },
                );
                Some((
                    id,
                    json!({
                        "date": json(row.get("date")),
                        "body": json(row.get("body")),
                        "preview": json(row.get("preview")),
                        "author": author,
                        "model": json(row.get("model")),
                        "res_id": json(row.get("res_id")),
                        "record_name": json(row.get("record_name")),
                        "message_type": json(row.get("message_type")),
                    }),
                ))
            })
            .collect())
    }
}
