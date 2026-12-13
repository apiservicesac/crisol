use std::collections::HashMap;

use crisol_core::{Domain, DomainOperator, FieldValues, Order, Value};
use crisol_module_base::models::Partner;
use crisol_orm::{Attachment, Environment, OrmError, SearchOptions};
use serde_json::{Value as Json, json};

use super::{ChatterTracking, ChatterValues};
use crate::models::{ActivityType, Message, MessageSubtype};

pub struct ChatterMessages;

impl ChatterMessages {
    pub async fn read(
        environment: &mut Environment,
        model: &str,
        res_id: i64,
        limit: i64,
    ) -> Result<Vec<Json>, OrmError> {
        let domain = Domain::equal("model", json!(model))
            .and(Domain::equal("res_id", json!(res_id)))
            .and(Domain::condition(
                "message_type",
                DomainOperator::NotEqual,
                json!("user_notification"),
            ));
        let rows = environment
            .search_read(
                Message::NAME,
                &domain,
                &[
                    "id",
                    "date",
                    "body",
                    "subject",
                    "message_type",
                    "subtype_id",
                    "author_id",
                    "email_from",
                    "attachment_ids",
                    "tracking_value_ids",
                    "is_internal",
                    "mail_activity_type_id",
                ],
                &SearchOptions::new()
                    .order(Order::by_descending("id"))
                    .limit(limit),
            )
            .await?;
        let authors = ChatterValues::names(environment, Partner::NAME, &rows, "author_id").await?;
        let activity_types = ChatterValues::names(
            environment,
            ActivityType::NAME,
            &rows,
            "mail_activity_type_id",
        )
        .await?;
        let subtypes = Self::subtypes(environment, &rows).await?;
        let attachments = Self::attachments(environment, &rows).await?;
        let tracking = ChatterTracking::of(environment, &rows).await?;
        Ok(rows
            .iter()
            .map(|row| {
                Self::message(
                    row,
                    &authors,
                    &activity_types,
                    &subtypes,
                    &attachments,
                    &tracking,
                )
            })
            .collect())
    }

    fn message(
        row: &FieldValues,
        authors: &HashMap<i64, String>,
        activity_types: &HashMap<i64, String>,
        subtypes: &HashMap<i64, Json>,
        attachments: &HashMap<i64, Json>,
        tracking: &HashMap<i64, Vec<Json>>,
    ) -> Json {
        let id = row
            .get("id")
            .and_then(Value::as_integer)
            .unwrap_or_default();
        let subtype = row
            .get("subtype_id")
            .and_then(Value::as_integer)
            .and_then(|subtype_id| subtypes.get(&subtype_id).cloned())
            .unwrap_or(Json::Bool(false));
        json!({
            "id": id,
            "date": ChatterValues::json(row.get("date")),
            "body": ChatterValues::json(row.get("body")),
            "subject": ChatterValues::json(row.get("subject")),
            "message_type": ChatterValues::json(row.get("message_type")),
            "subtype": subtype,
            "is_note": ChatterValues::json(row.get("is_internal")),
            "author": ChatterValues::pair(authors, row.get("author_id")),
            "email_from": ChatterValues::json(row.get("email_from")),
            "activity_type": ChatterValues::pair(activity_types, row.get("mail_activity_type_id")),
            "attachments": ChatterValues::ids(row.get("attachment_ids"))
                .iter()
                .filter_map(|attachment_id| attachments.get(attachment_id).cloned())
                .collect::<Vec<_>>(),
            "tracking": tracking.get(&id).cloned().unwrap_or_default(),
        })
    }

    async fn subtypes(
        environment: &mut Environment,
        rows: &[FieldValues],
    ) -> Result<HashMap<i64, Json>, OrmError> {
        let ids = ChatterValues::linked_ids(rows, "subtype_id");
        let subtypes = environment
            .browse(MessageSubtype::NAME, ids)
            .read(environment, &["id", "name", "internal"])
            .await?;
        Ok(subtypes
            .iter()
            .filter_map(|row| {
                let id = row.get("id").and_then(Value::as_integer)?;
                Some((
                    id,
                    json!({
                        "id": id,
                        "name": ChatterValues::json(row.get("name")),
                        "internal": ChatterValues::json(row.get("internal")),
                    }),
                ))
            })
            .collect())
    }

    async fn attachments(
        environment: &mut Environment,
        rows: &[FieldValues],
    ) -> Result<HashMap<i64, Json>, OrmError> {
        let ids: Vec<i64> = rows
            .iter()
            .flat_map(|row| ChatterValues::ids(row.get("attachment_ids")))
            .collect();
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        let attachments = environment
            .browse(Attachment::NAME, ids)
            .read(
                environment,
                &["id", "name", "mimetype", "file_size", "checksum"],
            )
            .await?;
        Ok(attachments
            .iter()
            .filter_map(|row| {
                let id = row.get("id").and_then(Value::as_integer)?;
                Some((
                    id,
                    json!({
                        "id": id,
                        "name": ChatterValues::json(row.get("name")),
                        "mimetype": ChatterValues::json(row.get("mimetype")),
                        "file_size": ChatterValues::json(row.get("file_size")),
                        "checksum": ChatterValues::json(row.get("checksum")),
                    }),
                ))
            })
            .collect())
    }
}
