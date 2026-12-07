use chrono::{DateTime, Utc};
use crisol_core::typed::Many2one;
use crisol_macros::model;

use crate::models::User;

/// `auth.session`: a logged-in browser. Only a hash of the token is stored.
#[model(
    name = "auth.session",
    unaudited,
    description = "Session",
    order = "id desc",
    unique = "token_hash"
)]
pub struct Session {
    pub id: i64,
    #[field(
        string = "Token hash",
        help = "SHA-256 of the session token",
        required,
        sensitive
    )]
    pub token_hash: String,
    #[field(
        string = "User",
        help = "Owner of the session",
        required,
        on_delete = "cascade"
    )]
    pub user_id: Many2one<User>,
    #[field(
        string = "Expires",
        help = "The session stops working after this moment",
        required
    )]
    pub expires_at: DateTime<Utc>,
    #[field(
        string = "Identity checked",
        help = "When the user last confirmed their password in this session"
    )]
    pub identity_checked_at: Option<DateTime<Utc>>,
    #[field(
        string = "Second factor pending",
        help = "The password was checked and the session waits for the second factor (Odoo's pre-authenticated session); it opens nothing until then"
    )]
    pub second_factor_pending: bool,
}
