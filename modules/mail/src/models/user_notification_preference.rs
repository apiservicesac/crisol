use crisol_macros::extend;

/// How a user is told of the messages of the records they follow (Odoo's
/// `res.users.notification_type`): by email, or in Crisol's inbox.
#[extend(model = "res.users")]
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
