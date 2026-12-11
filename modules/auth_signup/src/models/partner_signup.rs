use chrono::{DateTime, Utc};
use crisol_macros::extend;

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
