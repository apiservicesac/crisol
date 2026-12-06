use chrono::NaiveDate;
use crisol_core::typed::Many2one;
use crisol_macros::{methods, model};
use crisol_module_base::models::User;
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use super::ActivityType;
use crate::services::{ActivitySummary, NextActivityField};

/// `mail.activity.mixin`: the activities of a record, summed up by its
/// next one (its state, deadline, type, summary and assignee) for lists
/// and kanban cards. The activities themselves are `mail.activity` records
/// pointing at the record.
#[model(
    name = "mail.activity.mixin",
    description = "Activity Mixin",
    abstract_model
)]
pub struct ActivityMixin {
    pub id: i64,
    #[field(
        string = "Activity State",
        selection = [("overdue", "Overdue"), ("today", "Today"), ("planned", "Planned")],
        compute = "compute_activity_state",
        depends = ["id"],
        help = "Status based on activities\nOverdue: Due date is already passed\nToday: Activity date is today\nPlanned: Future activities."
    )]
    pub activity_state: Option<String>,
    #[field(
        string = "Responsible User",
        compute = "compute_activity_user_id",
        depends = ["id"]
    )]
    pub activity_user_id: Option<Many2one<User>>,
    #[field(
        string = "Next Activity Type",
        compute = "compute_activity_type_id",
        depends = ["id"]
    )]
    pub activity_type_id: Option<Many2one<ActivityType>>,
    #[field(
        string = "Next Activity Deadline",
        compute = "compute_activity_date_deadline",
        depends = ["id"]
    )]
    pub activity_date_deadline: Option<NaiveDate>,
    #[field(
        string = "Next Activity Summary",
        compute = "compute_activity_summary",
        depends = ["id"]
    )]
    pub activity_summary: Option<String>,
}

#[methods]
impl ActivityMixin {
    #[api(private)]
    async fn compute_activity_state(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        ActivitySummary::compute(
            environment,
            records.model(),
            &arguments,
            NextActivityField::State,
        )
        .await
    }

    #[api(private)]
    async fn compute_activity_user_id(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        ActivitySummary::compute(
            environment,
            records.model(),
            &arguments,
            NextActivityField::User,
        )
        .await
    }

    #[api(private)]
    async fn compute_activity_type_id(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        ActivitySummary::compute(
            environment,
            records.model(),
            &arguments,
            NextActivityField::Type,
        )
        .await
    }

    #[api(private)]
    async fn compute_activity_date_deadline(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        ActivitySummary::compute(
            environment,
            records.model(),
            &arguments,
            NextActivityField::Deadline,
        )
        .await
    }

    #[api(private)]
    async fn compute_activity_summary(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        ActivitySummary::compute(
            environment,
            records.model(),
            &arguments,
            NextActivityField::Summary,
        )
        .await
    }
}
