use crisol_core::typed::Many2one;
use crisol_macros::model;

use crate::models::User;

/// `audit.log`: who changed what through the API, and when (`create_date`).
#[model(
    name = "audit.log",
    description = "Audit entry",
    order = "id desc",
    unaudited
)]
pub struct AuditEntry {
    pub id: i64,
    #[field(help = "Model of the changed records", required, index)]
    pub model: String,
    #[field(string = "Record IDs", help = "Ids of the changed records", required)]
    pub record_ids: serde_json::Value,
    #[field(
        help = "What happened",
        selection = [("create", "Created"), ("write", "Updated"), ("unlink", "Deleted"), ("call", "Method call"), ("simulate", "Seen as")],
        required
    )]
    pub operation: String,
    #[field(help = "Method name, for method calls")]
    pub method: Option<String>,
    #[field(string = "User", help = "Who did it")]
    pub user_id: Many2one<User>,
    #[field(help = "Values sent with the change")]
    pub changes: serde_json::Value,
}
