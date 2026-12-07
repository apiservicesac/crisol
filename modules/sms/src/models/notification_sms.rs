use crisol_macros::extend;

/// Notifications sent by SMS (Odoo's `mail.notification` in `sms`): the
/// number, the `sms.sms` it became and the gateway's failures.
#[extend(model = "mail.notification")]
pub struct NotificationSms {
    #[field(
        string = "Notification Type",
        selection = [("inbox", "Inbox"), ("email", "Email"), ("sms", "SMS")],
        default = "inbox",
        required,
        index
    )]
    pub notification_type: String,
    #[field(string = "SMS ID", index)]
    pub sms_id_int: Option<i64>,
    #[field(string = "SMS Number")]
    pub sms_number: Option<String>,
    #[field(
        string = "Failure type",
        selection = [
            ("unknown", "Unknown error"),
            ("mail_email_invalid", "Invalid email address"),
            ("mail_email_missing", "Missing email address"),
            ("mail_smtp", "Connection failed (outgoing mail server problem)"),
            ("sms_number_missing", "Missing Number"),
            ("sms_number_format", "Wrong Number Format"),
            ("sms_country_not_supported", "Country Not Supported"),
            ("sms_server", "Server Error"),
            ("sms_acc", "Unregistered Account")
        ]
    )]
    pub failure_type: Option<String>,
}
