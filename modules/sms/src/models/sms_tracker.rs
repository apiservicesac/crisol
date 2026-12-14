use crisol_core::typed::Many2one;
use crisol_macros::model;
use crisol_module_mail::models::Notification;

#[model(
    name = "sms.tracker",
    description = "Link SMS to mailing/sms tracking models",
    rec_name = "sms_uuid",
    unique = "sms_uuid"
)]
pub struct SmsTracker {
    pub id: i64,
    #[field(string = "SMS uuid", required, index)]
    pub sms_uuid: String,
    #[field(string = "Mail Notification", index, on_delete = "cascade")]
    pub mail_notification_id: Option<Many2one<Notification>>,
}
