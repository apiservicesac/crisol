use crisol_core::typed::Many2one;
use crisol_macros::model;
use crisol_module_base::models::User;

#[model(
    name = "auth.totp.rate.limit.log",
    description = "TOTP rate limit logs",
    owner = "user_id",
    order = "id desc"
)]
pub struct RateLimitLog {
    pub id: i64,
    #[field(string = "User", required, index, on_delete = "cascade")]
    pub user_id: Many2one<User>,
    #[field(string = "IP")]
    pub ip: Option<String>,
    #[field(
        string = "Limit Type",
        selection = [("send_email", "Send Email"), ("code_check", "Code Checking")]
    )]
    pub limit_type: Option<String>,
}
