use crisol_macros::model;
use crisol_module_mail::models::MailThread;

#[model(
    name = "phone.blacklist",
    description = "Phone Blacklist",
    order = "id desc",
    rec_name = "number",
    unique = "number",
    inherit = MailThread::NAME
)]
pub struct PhoneBlacklist {
    pub id: i64,
    #[field(
        string = "Phone Number",
        help = "Number should be E164 formatted",
        required,
        index
    )]
    pub number: String,
    #[field(string = "Active", default = true)]
    pub active: bool,
}
