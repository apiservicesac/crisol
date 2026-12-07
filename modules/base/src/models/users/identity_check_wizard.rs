use crisol_core::Value;
use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use crate::models::FormOnlyValue;
use crate::services::IdentityCheck;

/// `res.users.identitycheck`: the password dialog of Odoo's identity check.
/// It keeps the action that asked for it and runs it once the password is
/// confirmed; the password itself is never stored.
#[model(
    name = "res.users.identitycheck",
    description = "Password Check Wizard",
    transient
)]
pub struct IdentityCheckWizard {
    pub id: i64,
    #[field(
        string = "Request",
        help = "The action to run once the password is confirmed",
        readonly,
        sensitive
    )]
    pub request: Option<String>,
    #[field(
        string = "Auth Method",
        help = "How the user confirms their identity",
        selection = [("password", "Password")],
        default = "password"
    )]
    pub auth_method: String,
    #[field(
        string = "Password",
        help = "The user's current password, sent with the confirmation and never stored",
        compute = FormOnlyValue,
        inverse = FormOnlyValue,
        depends = ["id"]
    )]
    pub password: Option<String>,
}

#[methods]
impl IdentityCheckWizard {
    /// Confirm Password: checks it, then runs the action that asked for it
    #[api(write)]
    async fn run_check(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let password = arguments
            .get("password")
            .and_then(Json::as_str)
            .unwrap_or_default();
        IdentityCheck::confirm(environment, password).await?;
        let requests = environment
            .as_superuser(async |environment| records.read(environment, &["request"]).await)
            .await;
        let request: Json = requests?
            .first()
            .and_then(|record| record.get("request"))
            .and_then(Value::as_text)
            .and_then(|text| serde_json::from_str(text).ok())
            .unwrap_or_default();
        let model = request["model"].as_str().unwrap_or_default();
        let ids: Vec<i64> = request["ids"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Json::as_i64)
            .collect();
        let method = request["method"].as_str().unwrap_or_default();
        environment
            .browse(model, ids)
            .call(environment, method, request["arguments"].clone())
            .await
    }
}
