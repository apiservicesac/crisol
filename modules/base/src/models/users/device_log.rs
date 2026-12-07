use chrono::{DateTime, Utc};
use crisol_core::typed::Many2one;
use crisol_macros::model;

use crate::models::User;

/// `res.device.log`: the activity of a session over time, a row each time it
/// is seen again after a while or from another address.
#[model(
    name = "res.device.log",
    description = "Device Log",
    order = "id desc",
    unaudited
)]
pub struct DeviceLog {
    pub id: i64,
    #[field(
        string = "Session Identifier",
        help = "Identifies the session without revealing its token",
        required,
        index
    )]
    pub session_identifier: String,
    #[field(string = "Platform", help = "Operating system of the device")]
    pub platform: Option<String>,
    #[field(string = "Browser", help = "Browser or application used")]
    pub browser: Option<String>,
    #[field(string = "IP Address", help = "Address the device connected from")]
    pub ip_address: Option<String>,
    #[field(string = "Country", help = "Country of the address")]
    pub country: Option<String>,
    #[field(string = "City", help = "City of the address")]
    pub city: Option<String>,
    #[field(
        string = "Device Type",
        help = "Computer or mobile device",
        selection = [("computer", "Computer"), ("mobile", "Mobile")]
    )]
    pub device_type: Option<String>,
    #[field(
        string = "User",
        help = "User of the session",
        index,
        on_delete = "cascade"
    )]
    pub user_id: Many2one<User>,
    #[field(string = "First Activity", help = "When the session was first seen")]
    pub first_activity: Option<DateTime<Utc>>,
    #[field(
        string = "Last Activity",
        help = "When the session was last seen",
        index
    )]
    pub last_activity: Option<DateTime<Utc>>,
    #[field(
        string = "Revoked",
        help = "If True, the session file corresponding to this device no longer exists on the filesystem.",
        default = false
    )]
    pub revoked: bool,
}
