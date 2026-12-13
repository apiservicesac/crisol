use crisol_core::typed::Many2one;
use crisol_macros::extend;
use crisol_module_base::models::ServerAction;

use super::SmsTemplate;

#[extend(model = ServerAction::NAME)]
pub struct ServerActionSms {
    #[field(
        string = "Type",
        help = "What the action does on each record it runs on.",
        selection = [
            ("object_write", "Update Record"),
            ("next_activity", "Create Activity"),
            ("mail_post", "Send Email"),
            ("sms", "Send SMS"),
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
        string = "SMS Template",
        help = "Template rendered for each record.",
        on_delete = "set_null"
    )]
    pub sms_template_id: Option<Many2one<SmsTemplate>>,
    #[field(
        string = "Send SMS As",
        help = "SMS: sent without a trace on the record. SMS and note: sent and logged on the record. Note only: logged on the record, nothing sent.",
        selection = [("sms", "SMS (without note)"), ("comment", "SMS (with note)"), ("note", "Note only")],
        default = "sms"
    )]
    pub sms_method: Option<String>,
}
