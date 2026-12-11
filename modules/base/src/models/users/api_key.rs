use chrono::{DateTime, Utc};
use crisol_core::typed::Many2one;
use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};

use crate::models::User;
use crate::services::IdentityCheck;

/// `res.users.apikeys`: keys a user's programs send as `Authorization: Bearer
/// <key>` instead of logging in. Only a hash of the key is stored; the key
/// itself is shown once, when it is generated.
#[model(
    name = "res.users.apikeys",
    description = "Users API Keys",
    order = "id desc",
    rec_name = "name"
)]
pub struct ApiKey {
    pub id: i64,
    #[field(
        string = "Description",
        help = "What the key is used for",
        required,
        readonly
    )]
    pub name: String,
    #[field(
        string = "User",
        help = "User the key logs in as",
        required,
        readonly,
        index,
        on_delete = "cascade"
    )]
    pub user_id: Many2one<User>,
    #[field(
        string = "Scope",
        help = "What the key may be used for; empty means the whole API",
        readonly
    )]
    pub scope: Option<String>,
    #[field(
        string = "Expiration Date",
        help = "The key stops working after this moment; empty means it never expires",
        readonly
    )]
    pub expiration_date: Option<DateTime<Utc>>,
    #[field(
        string = "Index",
        help = "First characters of the key, to find it",
        required,
        readonly,
        sensitive,
        index
    )]
    pub index: String,
    #[field(
        string = "Key",
        help = "SHA-256 of the key",
        required,
        readonly,
        sensitive
    )]
    pub key: String,
}

#[methods]
impl ApiKey {
    #[api(
        write,
        permission = "res.users.apikeys.unlink",
        description = "Delete API key: after the identity check, the key stops working"
    )]
    async fn remove(
        environment: &mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        if let Some(check) =
            IdentityCheck::require(environment, &records, "remove", &arguments).await?
        {
            return Ok(check);
        }
        records.unlink(environment).await?;
        Ok(serde_json::json!({ "type": "ir.actions.act_window_close" }))
    }
}
