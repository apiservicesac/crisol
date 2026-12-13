use crisol_core::typed::{Html, Many2many, Many2one};
use crisol_macros::extend;
use crisol_module_base::models::{Partner, ServerAction, User};

use super::{ActivityType, MailTemplate};

#[extend(model = ServerAction::NAME)]
pub struct ServerActionMail {
    #[field(
        string = "Type",
        help = "What the action does on each record it runs on.",
        selection = [
            ("object_write", "Update Record"),
            ("next_activity", "Create Activity"),
            ("mail_post", "Send Email"),
            ("followers", "Add Followers"),
            ("remove_followers", "Remove Followers"),
            ("object_create", "Create Record"),
            ("object_copy", "Duplicate Record"),
            ("webhook", "Send Webhook Notification"),
            ("multi", "Multi Actions"),
        ],
        default = "object_write",
        required
    )]
    pub state: String,
    #[field(
        string = "Email Template",
        help = "Template rendered for each record.",
        on_delete = "set_null"
    )]
    pub template_id: Option<Many2one<MailTemplate>>,
    #[field(
        string = "Send as",
        help = "Email: sent to the recipients of the template. Message: posted on the record and sent to its followers. Note: posted on the record, internal only.",
        selection = [("email", "Email"), ("comment", "Message"), ("note", "Note")],
        default = "email"
    )]
    pub mail_post_method: Option<String>,
    #[field(
        string = "Followers",
        help = "Contacts the action adds to, or removes from, the followers.",
        relation = "ir_act_server_res_partner_rel",
        column = "server_id",
        comodel_column = "partner_id"
    )]
    pub partner_ids: Many2many<Partner>,
    #[field(string = "Activity Type", on_delete = "restrict")]
    pub activity_type_id: Option<Many2one<ActivityType>>,
    #[field(string = "Title")]
    pub activity_summary: Option<String>,
    #[field(string = "Note")]
    pub activity_note: Option<Html>,
    #[field(string = "Due Date In", default = 0)]
    pub activity_date_deadline_range: i64,
    #[field(
        string = "Due type",
        selection = [("days", "Days"), ("weeks", "Weeks"), ("months", "Months")],
        default = "days"
    )]
    pub activity_date_deadline_range_type: Option<String>,
    #[field(
        string = "User Type",
        help = "Specific user: the activity goes to that user. Dynamic user: to the user in a field of the record.",
        selection = [("specific", "Specific User"), ("generic", "Dynamic User (based on record)")],
        default = "specific"
    )]
    pub activity_user_type: Option<String>,
    #[field(string = "Responsible", on_delete = "set_null")]
    pub activity_user_id: Option<Many2one<User>>,
    #[field(
        string = "User Field",
        help = "Field of the record holding the user who gets the activity.",
        default = "user_id"
    )]
    pub activity_user_field_name: Option<String>,
}
