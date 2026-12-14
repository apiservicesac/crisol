use crisol_core::{Domain, Order};
use crisol_module_base::models::User;
use crisol_orm::{Environment, Operation, OrmError, RecordSet, SearchOptions};
use serde_json::{Value as Json, json};

use super::{ChatterMessages, ChatterValues, CurrentPartner, ScheduledMessages};
use crate::models::{Activity, ActivityType, Follower};

pub struct ChatterData;

impl ChatterData {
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
            .ensure_operation(&model, &Operation::Write, &[res_id])
            .await
            .is_ok();
        let limit = arguments
            .get("limit")
            .and_then(Json::as_i64)
            .unwrap_or(Self::DEFAULT_LIMIT);
        let partner_id = CurrentPartner::of(environment).await?;

        environment
            .as_superuser(async |environment| {
                let messages = ChatterMessages::read(environment, &model, res_id, limit).await?;
                let followers = Self::followers(environment, &model, res_id).await?;
                let activities = Self::activities(environment, &model, res_id).await?;
                let scheduled = ScheduledMessages::of_record(environment, &model, res_id).await?;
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
                    "scheduled_messages": scheduled,
                }))
            })
            .await
    }

    async fn followers(
        environment: &mut Environment,
        model: &str,
        res_id: i64,
    ) -> Result<Vec<Json>, OrmError> {
        let domain =
            Domain::equal("res_model", json!(model)).and(Domain::equal("res_id", json!(res_id)));
        let rows = environment
            .search_read(
                Follower::NAME,
                &domain,
                &["id", "partner_id", "name", "email", "is_active"],
                &SearchOptions::new(),
            )
            .await?;
        Ok(rows
            .iter()
            .map(|row| {
                json!({
                    "id": ChatterValues::json(row.get("id")),
                    "partner_id": ChatterValues::json(row.get("partner_id")),
                    "name": ChatterValues::json(row.get("name")),
                    "email": ChatterValues::json(row.get("email")),
                    "is_active": ChatterValues::json(row.get("is_active")),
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
            Domain::equal("res_model", json!(model)).and(Domain::equal("res_id", json!(res_id)));
        let rows = environment
            .search_read(
                Activity::NAME,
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
                &SearchOptions::new().order(Order::by("date_deadline").then_by("id")),
            )
            .await?;
        let types =
            ChatterValues::names(environment, ActivityType::NAME, &rows, "activity_type_id")
                .await?;
        let users = ChatterValues::names(environment, User::NAME, &rows, "user_id").await?;
        let creators = ChatterValues::names(environment, User::NAME, &rows, "create_uid").await?;
        Ok(rows
            .iter()
            .map(|row| {
                json!({
                    "id": ChatterValues::json(row.get("id")),
                    "activity_type": ChatterValues::pair(&types, row.get("activity_type_id")),
                    "activity_category": ChatterValues::json(row.get("activity_category")),
                    "icon": ChatterValues::json(row.get("icon")),
                    "summary": ChatterValues::json(row.get("summary")),
                    "note": ChatterValues::json(row.get("note")),
                    "date_deadline": ChatterValues::json(row.get("date_deadline")),
                    "state": ChatterValues::json(row.get("state")),
                    "user": ChatterValues::pair(&users, row.get("user_id")),
                    "create_user": ChatterValues::pair(&creators, row.get("create_uid")),
                    "create_date": ChatterValues::json(row.get("create_date")),
                })
            })
            .collect())
    }
}
