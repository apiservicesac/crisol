use chrono::NaiveDate;
use crisol_core::typed::{Html, Many2one};
use crisol_macros::{methods, model};
use crisol_module_base::models::{ReflectedModel, User};
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use super::ActivityType;
use crate::services::{ActivityCompletion, ActivityGroups, ActivityStates, DocumentNames};

/// `mail.activity`: something to do on a record (`res_model`, `res_id`) by
/// a user before a deadline. Marking it done logs a message on the record
/// and archives it.
#[model(
    name = "mail.activity",
    description = "Activity",
    order = "date_deadline, id",
    rec_name = "summary"
)]
pub struct Activity {
    pub id: i64,
    #[field(string = "Related Document Model", required, index)]
    pub res_model: String,
    #[field(
        string = "Document Model",
        compute = "compute_res_model_id",
        store,
        depends = ["res_model"],
        on_delete = "cascade",
        index
    )]
    pub res_model_id: Option<Many2one<ReflectedModel>>,
    #[field(
        string = "Related Document ID",
        required,
        index,
        model_field = "res_model"
    )]
    pub res_id: i64,
    #[field(
        string = "Document Name",
        compute = "compute_res_name",
        store,
        depends = ["res_model", "res_id"],
        help = "Display name of the related document."
    )]
    pub res_name: Option<String>,
    #[field(string = "Activity Type", on_delete = "restrict", index)]
    pub activity_type_id: Option<Many2one<ActivityType>>,
    #[field(
        related = "activity_type_id.category",
        selection = [("default", "None"), ("upload_file", "Upload Document"), ("phonecall", "Phonecall")]
    )]
    pub activity_category: Option<String>,
    #[field(
        related = "activity_type_id.decoration_type",
        selection = [("warning", "Alert"), ("danger", "Error")]
    )]
    pub activity_decoration: Option<String>,
    #[field(string = "Icon", related = "activity_type_id.icon")]
    pub icon: Option<String>,
    #[field(string = "Summary")]
    pub summary: Option<String>,
    #[field(string = "Note")]
    pub note: Option<Html>,
    #[field(string = "Due Date", required, index, default = today())]
    pub date_deadline: NaiveDate,
    #[field(string = "Done Date", readonly)]
    pub date_done: Option<NaiveDate>,
    #[field(string = "Feedback", text)]
    pub feedback: Option<String>,
    #[field(
        string = "Automated activity",
        readonly,
        help = "Indicates this activity has been created automatically and not by any user."
    )]
    pub automated: bool,
    #[field(
        string = "Assigned to",
        required,
        index,
        default = user(),
        on_delete = "cascade"
    )]
    pub user_id: Many2one<User>,
    #[field(
        string = "State",
        selection = [
            ("overdue", "Overdue"),
            ("today", "Today"),
            ("planned", "Planned"),
            ("done", "Done")
        ],
        compute = "compute_state",
        depends = ["date_deadline", "active"]
    )]
    pub state: Option<String>,
    #[field(default = true)]
    pub active: bool,
}

#[methods]
impl Activity {
    /// Mark Done: logs the activity on its record and archives it.
    #[api(write)]
    async fn action_done(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        ActivityCompletion::complete(environment, records.ids(), None).await?;
        Ok(Json::Bool(true))
    }

    /// Done with a feedback (`{"feedback": ".."}`), Odoo's `action_feedback`.
    #[api(write)]
    async fn action_feedback(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let feedback = arguments
            .get("feedback")
            .and_then(Json::as_str)
            .map(str::to_owned);
        ActivityCompletion::complete(environment, records.ids(), feedback).await?;
        Ok(Json::Bool(true))
    }

    /// The user's open activities by model, for the systray's activity
    /// menu and the My Activities page, see `ActivityGroups`.
    #[api(read)]
    async fn systray_activity_groups(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = (records, arguments);
        ActivityGroups::of(environment).await
    }

    /// Schedule and Save of the planning dialog: the record is saved by
    /// the dialog, which closes (Odoo's `action_close_dialog`).
    #[api(write)]
    async fn action_close_dialog(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = (environment, records, arguments);
        Ok(serde_json::json!({"type": "ir.actions.act_window_close"}))
    }

    #[api(private)]
    async fn compute_state(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        ActivityStates::compute(environment, &arguments).await
    }

    #[api(private)]
    async fn compute_res_model_id(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        DocumentNames::model_ids(environment, &arguments).await
    }

    #[api(private)]
    async fn compute_res_name(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        DocumentNames::names(environment, &arguments).await
    }
}
