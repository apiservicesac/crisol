use std::collections::HashMap;

use crisol_core::{DomainParser, FieldValues, Value};
use crisol_orm::{Environment, Operation, OrmError, RecordSet, SearchOptions};
use serde_json::{Value as Json, json};

use super::{CurrentPartner, FollowerSubscriptions};

/// What the chatter of one record shows, in one answer: its messages with
/// their author, subtype, attachments and tracked changes; its followers;
/// its open activities; whether the user follows it and may write on it.
/// The caller may read the record (the method's exposure checked it), so
/// the rest is read as the superuser, as Odoo's `/mail/thread/data`.
pub struct ChatterData;

impl ChatterData {
    pub const MESSAGE_MODEL: &'static str = "mail.message";
    pub const SUBTYPE_MODEL: &'static str = "mail.message.subtype";
    pub const TRACKING_MODEL: &'static str = "mail.tracking.value";
    pub const FIELD_MODEL: &'static str = "ir.model.fields";
    pub const ATTACHMENT_MODEL: &'static str = "ir.attachment";
    pub const ACTIVITY_MODEL: &'static str = "mail.activity";
    pub const PARTNER_MODEL: &'static str = "res.partner";
    pub const USER_MODEL: &'static str = "res.users";
    pub const ACTIVITY_TYPE_MODEL: &'static str = "mail.activity.type";
    /// Messages answered when the request gives no `limit`.
    pub const DEFAULT_LIMIT: i64 = 100;

    pub async fn of(
        environment: &mut Environment,
        records: &RecordSet,
        arguments: &Json,
    ) -> Result<Json, OrmError> {
        let model = records.model().to_owned();
        let Some(res_id) = records.ids().first().copied() else {
            return Ok(Json::Null);
        };
        let can_write = environment
            .ensure_operation(&model, Operation::WRITE, &[res_id])
            .await
            .is_ok();
        let limit = arguments
            .get("limit")
            .and_then(Json::as_i64)
            .unwrap_or(Self::DEFAULT_LIMIT);
        let partner_id = CurrentPartner::of(environment).await?;

        environment
            .as_superuser(async |environment| {
                let messages = Self::messages(environment, &model, res_id, limit).await?;
                let followers = Self::followers(environment, &model, res_id).await?;
                let activities = Self::activities(environment, &model, res_id).await?;
                let is_follower = followers
                    .iter()
                    .any(|follower| follower["partner_id"] == json!(partner_id));
                Ok::<Json, OrmError>(json!({
                    "can_write": can_write,
                    "is_follower": is_follower,
                    "partner_id": partner_id,
                    "messages": messages,
                    "followers": followers,
                    "activities": activities,
                }))
            })
            .await
    }

    async fn messages(
        environment: &mut Environment,
        model: &str,
        res_id: i64,
        limit: i64,
    ) -> Result<Vec<Json>, OrmError> {
        let domain = DomainParser::parse(&json!([
            ["model", "=", model],
            ["res_id", "=", res_id],
            ["message_type", "!=", "user_notification"]
        ]))?;
        let rows = environment
            .search_read(
                Self::MESSAGE_MODEL,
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
                &SearchOptions::new().order("id desc").limit(limit),
            )
            .await?;
        let authors = Self::names(environment, Self::PARTNER_MODEL, &rows, "author_id").await?;
        let activity_types = Self::names(
            environment,
            Self::ACTIVITY_TYPE_MODEL,
            &rows,
            "mail_activity_type_id",
        )
        .await?;
        let subtypes = Self::subtypes(environment, &rows).await?;
        let attachments = Self::attachments(environment, &rows).await?;
        let tracking = Self::tracking(environment, &rows).await?;
        Ok(rows
            .iter()
            .map(|row| {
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
                    "date": Self::json(row.get("date")),
                    "body": Self::json(row.get("body")),
                    "subject": Self::json(row.get("subject")),
                    "message_type": Self::json(row.get("message_type")),
                    "subtype": subtype,
                    "is_note": Self::json(row.get("is_internal")),
                    "author": Self::pair(&authors, row.get("author_id")),
                    "email_from": Self::json(row.get("email_from")),
                    "activity_type": Self::pair(&activity_types, row.get("mail_activity_type_id")),
                    "attachments": Self::ids(row.get("attachment_ids"))
                        .iter()
                        .filter_map(|attachment_id| attachments.get(attachment_id).cloned())
                        .collect::<Vec<_>>(),
                    "tracking": tracking.get(&id).cloned().unwrap_or_default(),
                })
            })
            .collect())
    }

    async fn subtypes(
        environment: &mut Environment,
        rows: &[FieldValues],
    ) -> Result<HashMap<i64, Json>, OrmError> {
        let ids = Self::linked_ids(rows, "subtype_id");
        let subtypes = environment
            .browse(Self::SUBTYPE_MODEL, ids)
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
                        "name": Self::json(row.get("name")),
                        "internal": Self::json(row.get("internal")),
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
            .flat_map(|row| Self::ids(row.get("attachment_ids")))
            .collect();
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        let attachments = environment
            .browse(Self::ATTACHMENT_MODEL, ids)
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
                        "name": Self::json(row.get("name")),
                        "mimetype": Self::json(row.get("mimetype")),
                        "file_size": Self::json(row.get("file_size")),
                        "checksum": Self::json(row.get("checksum")),
                    }),
                ))
            })
            .collect())
    }

    /// The tracked changes of each message: field label and type, values
    /// before and after (Odoo's `_tracking_value_format`).
    async fn tracking(
        environment: &mut Environment,
        rows: &[FieldValues],
    ) -> Result<HashMap<i64, Vec<Json>>, OrmError> {
        let ids: Vec<i64> = rows
            .iter()
            .flat_map(|row| Self::ids(row.get("tracking_value_ids")))
            .collect();
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        let values = environment
            .browse(Self::TRACKING_MODEL, ids)
            .read(environment, &[])
            .await?;
        let field_ids = Self::linked_ids(&values, "field_id");
        let fields = environment
            .browse(Self::FIELD_MODEL, field_ids)
            .read(environment, &["id", "field_description", "ttype"])
            .await?;
        let fields: HashMap<i64, (Json, String)> = fields
            .iter()
            .filter_map(|row| {
                Some((
                    row.get("id").and_then(Value::as_integer)?,
                    (
                        Self::json(row.get("field_description")),
                        row.get("ttype").and_then(Value::as_text)?.to_owned(),
                    ),
                ))
            })
            .collect();
        let mut tracking: HashMap<i64, Vec<Json>> = HashMap::new();
        for value in &values {
            let Some(message_id) = value.get("mail_message_id").and_then(Value::as_integer) else {
                continue;
            };
            let (label, field_type) = value
                .get("field_id")
                .and_then(Value::as_integer)
                .and_then(|field_id| fields.get(&field_id).cloned())
                .unwrap_or((Json::Bool(false), "char".to_owned()));
            tracking.entry(message_id).or_default().push(json!({
                "id": Self::json(value.get("id")),
                "field_label": label,
                "field_type": field_type,
                "old_value": Self::side(value, "old", &field_type),
                "new_value": Self::side(value, "new", &field_type),
            }));
        }
        Ok(tracking)
    }

    /// One side of a tracking value, read from the column of its type.
    fn side(value: &FieldValues, side: &str, field_type: &str) -> Json {
        let column = match field_type {
            "boolean" | "integer" => "integer",
            "float" | "monetary" => "float",
            "date" | "datetime" => "datetime",
            "text" | "html" => "text",
            _ => "char",
        };
        Self::json(value.get(&format!("{side}_value_{column}")))
    }

    async fn followers(
        environment: &mut Environment,
        model: &str,
        res_id: i64,
    ) -> Result<Vec<Json>, OrmError> {
        let domain =
            DomainParser::parse(&json!([["res_model", "=", model], ["res_id", "=", res_id]]))?;
        let rows = environment
            .search_read(
                FollowerSubscriptions::MODEL,
                &domain,
                &["id", "partner_id", "name", "email", "is_active"],
                &SearchOptions::new(),
            )
            .await?;
        Ok(rows
            .iter()
            .map(|row| {
                json!({
                    "id": Self::json(row.get("id")),
                    "partner_id": Self::json(row.get("partner_id")),
                    "name": Self::json(row.get("name")),
                    "email": Self::json(row.get("email")),
                    "is_active": Self::json(row.get("is_active")),
                })
            })
            .collect())
    }

    async fn activities(
        environment: &mut Environment,
        model: &str,
        res_id: i64,
    ) -> Result<Vec<Json>, OrmError> {
        let domain =
            DomainParser::parse(&json!([["res_model", "=", model], ["res_id", "=", res_id]]))?;
        let rows = environment
            .search_read(
                Self::ACTIVITY_MODEL,
                &domain,
                &[
                    "id",
                    "activity_type_id",
                    "activity_category",
                    "icon",
                    "summary",
                    "note",
                    "date_deadline",
                    "state",
                    "user_id",
                    "create_uid",
                    "create_date",
                ],
                &SearchOptions::new().order("date_deadline, id"),
            )
            .await?;
        let types = Self::names(
            environment,
            Self::ACTIVITY_TYPE_MODEL,
            &rows,
            "activity_type_id",
        )
        .await?;
        let users = Self::names(environment, Self::USER_MODEL, &rows, "user_id").await?;
        let creators = Self::names(environment, Self::USER_MODEL, &rows, "create_uid").await?;
        Ok(rows
            .iter()
            .map(|row| {
                json!({
                    "id": Self::json(row.get("id")),
                    "activity_type": Self::pair(&types, row.get("activity_type_id")),
                    "activity_category": Self::json(row.get("activity_category")),
                    "icon": Self::json(row.get("icon")),
                    "summary": Self::json(row.get("summary")),
                    "note": Self::json(row.get("note")),
                    "date_deadline": Self::json(row.get("date_deadline")),
                    "state": Self::json(row.get("state")),
                    "user": Self::pair(&users, row.get("user_id")),
                    "create_user": Self::pair(&creators, row.get("create_uid")),
                    "create_date": Self::json(row.get("create_date")),
                })
            })
            .collect())
    }

    async fn names(
        environment: &mut Environment,
        model: &str,
        rows: &[FieldValues],
        field: &str,
    ) -> Result<HashMap<i64, String>, OrmError> {
        let ids = Self::linked_ids(rows, field);
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        environment.display_names(model, &ids).await
    }

    fn linked_ids(rows: &[FieldValues], field: &str) -> Vec<i64> {
        let mut ids: Vec<i64> = rows
            .iter()
            .filter_map(|row| row.get(field).and_then(Value::as_integer))
            .collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    }

    fn ids(value: Option<&Value>) -> Vec<i64> {
        match value {
            Some(Value::Ids(ids)) => ids.clone(),
            _ => Vec::new(),
        }
    }

    /// `[id, name]` of a many2one, or false.
    fn pair(names: &HashMap<i64, String>, value: Option<&Value>) -> Json {
        match value.and_then(Value::as_integer) {
            Some(id) => json!([id, names.get(&id).cloned().unwrap_or_default()]),
            None => Json::Bool(false),
        }
    }

    fn json(value: Option<&Value>) -> Json {
        match value {
            None | Some(Value::Null) => Json::Bool(false),
            Some(value) => value.to_json(),
        }
    }
}
