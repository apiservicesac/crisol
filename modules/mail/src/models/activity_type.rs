use crisol_core::typed::{Html, Many2one};
use crisol_macros::model;
use crisol_module_base::models::User;

/// `mail.activity.type`: a kind of activity (to-do, call, email, upload a
/// document) with its icon, default summary and default delay.
#[model(
    name = "mail.activity.type",
    description = "Activity Type",
    order = "sequence, id"
)]
pub struct ActivityType {
    pub id: i64,
    #[field(string = "Name", required, translate)]
    pub name: String,
    #[field(string = "Default Summary", translate)]
    pub summary: Option<String>,
    #[field(string = "Sequence", default = 10)]
    pub sequence: i64,
    #[field(default = true)]
    pub active: bool,
    #[field(
        string = "Schedule",
        default = 0,
        help = "Number of days/week/month before executing the action. It allows to plan the action deadline."
    )]
    pub delay_count: i64,
    #[field(
        string = "Delay units",
        selection = [("days", "days"), ("weeks", "weeks"), ("months", "months")],
        default = "days",
        required,
        help = "Unit of delay"
    )]
    pub delay_unit: String,
    #[field(
        string = "Delay Type",
        selection = [
            ("current_date", "after previous activity completion date"),
            ("previous_activity", "after previous activity deadline")
        ],
        default = "previous_activity",
        required,
        help = "Type of delay"
    )]
    pub delay_from: String,
    #[field(string = "Icon", help = "Font awesome icon e.g. fa-tasks")]
    pub icon: Option<String>,
    #[field(
        string = "Decoration Type",
        selection = [("warning", "Alert"), ("danger", "Error")],
        help = "Change the background color of the related activities of this type."
    )]
    pub decoration_type: Option<String>,
    #[field(
        string = "Model",
        help = "Specify a model if the activity should be specific to a model and not available when managing activities for other models."
    )]
    pub res_model: Option<String>,
    #[field(
        string = "Action",
        selection = [
            ("default", "None"),
            ("upload_file", "Upload Document"),
            ("phonecall", "Phonecall")
        ],
        default = "default",
        help = "Actions may trigger specific behavior like opening calendar view or automatically mark as done when a document is uploaded"
    )]
    pub category: Option<String>,
    #[field(string = "Default User", on_delete = "set_null")]
    pub default_user_id: Option<Many2one<User>>,
    #[field(string = "Default Note", translate)]
    pub default_note: Option<Html>,
}
