use chrono::{DateTime, Utc};
use crisol_core::typed::Many2one;
use crisol_macros::model;
use crisol_module_base::models::User;

/// `auth_totp.device`: a browser a user chose to trust after giving their
/// second factor ("Don't ask again on this device"). The browser keeps a
/// random key in its `td_id` cookie; the database keeps its SHA-256, as
/// for API keys (Odoo stores them as `browser` API keys).
#[model(
    name = "auth_totp.device",
    unaudited,
    description = "Authentication Device",
    order = "id desc"
)]
pub struct TrustedDevice {
    pub id: i64,
    #[field(string = "Description", required, readonly)]
    pub name: String,
    #[field(string = "User", required, index, on_delete = "cascade", readonly)]
    pub user_id: Many2one<User>,
    #[field(
        string = "Key",
        help = "SHA-256 of the key the browser keeps",
        required,
        sensitive,
        readonly
    )]
    pub key: String,
    #[field(string = "Expiration Date", readonly)]
    pub expiration_date: Option<DateTime<Utc>>,
}
