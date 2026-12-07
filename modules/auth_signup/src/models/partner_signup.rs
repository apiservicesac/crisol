use chrono::{DateTime, Utc};
use crisol_macros::extend;

/// The signup link of a contact (Odoo's `res.partner` in `auth_signup`):
/// the database keeps only the SHA-256 of the token sent by email, its
/// kind and when it expires.
#[extend(model = "res.partner")]
pub struct PartnerSignup {
    #[field(
        string = "Signup Token",
        help = "SHA-256 of the token of the signup link sent by email.",
        sensitive,
        readonly
    )]
    pub signup_token: Option<String>,
    #[field(string = "Signup Token Type", readonly)]
    pub signup_type: Option<String>,
    #[field(string = "Signup Expiration", readonly)]
    pub signup_expiration: Option<DateTime<Utc>>,
}
