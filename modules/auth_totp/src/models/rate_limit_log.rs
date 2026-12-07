use crisol_core::typed::Many2one;
use crisol_macros::model;
use crisol_module_base::models::User;

/// `auth.totp.rate.limit.log`: one attempt to check a code or to send one
/// by email, so a user gets at most five of each an hour (Odoo's
/// `TOTP_RATE_LIMITS`).
#[model(
    name = "auth.totp.rate.limit.log",
    unaudited,
    description = "TOTP rate limit logs",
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
