use crisol_macros::extend;
use crisol_module_base::models::User;

#[extend(model = User::NAME)]
pub struct UserNotificationPreference {
    #[field(
        string = "Notification",
        selection = [("email", "By Emails"), ("inbox", "In Crisol")],
        default = "email",
        required,
        help = "Policy on how to handle Chatter notifications:\n- By Emails: notifications are sent to your email address\n- In Crisol: notifications appear in your Crisol Inbox"
    )]
    pub notification_type: String,
}
