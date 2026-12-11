use chrono::{DateTime, Utc};
use crisol_core::typed::Many2one;
use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};

use crate::models::User;
use crate::services::DeviceRevocation;

#[model(
    name = "res.device",
    description = "Devices",
    order = "last_activity desc, id desc",
    unique = "session_identifier"
)]
pub struct Device {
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

#[methods]
impl Device {
    #[api(read)]
    async fn revoke(
        environment: &mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        let _ = arguments;
        DeviceRevocation::revoke(environment, &records).await?;
        Ok(serde_json::Value::Bool(true))
    }
}
