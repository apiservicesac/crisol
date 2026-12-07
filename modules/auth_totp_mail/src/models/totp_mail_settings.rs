use crisol_macros::{extend, methods};
use crisol_module_base::services::ConfigParameters;
use crisol_orm::{ComputeArguments, Environment, NextMethod, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use crate::services::TotpMailPolicy;

/// General Settings ▸ Permissions ▸ Enforce two-factor authentication
/// (Odoo's `auth_totp_mail` settings): the policy is saved in
/// `auth_totp.policy`; the checkbox reads whether there is one.
#[extend(model = "res.config.settings")]
pub struct TotpMailSettings {
    #[field(string = "Enforce two-factor authentication")]
    pub auth_totp_enforce: bool,
    #[field(
        string = "Two-factor authentication enforcing policy",
        selection = [("employee_required", "Employees only"), ("all_required", "All users")],
        config_parameter = "auth_totp.policy"
    )]
    pub auth_totp_policy: Option<String>,
}

#[methods]
impl TotpMailSettings {
    pub const ONCHANGE_FIELDS: [&'static str; 1] = ["auth_totp_enforce"];
    pub const ONCHANGE_METHOD: &'static str = "onchange_auth_totp_enforce";

    #[override_of("get_values")]
    async fn get_values(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
        next: NextMethod,
    ) -> Result<Json, OrmError> {
        let mut values = next.call(environment, records, arguments).await?;
        let enforced = ConfigParameters::get_str(environment, TotpMailPolicy::PARAMETER)
            .await?
            .is_some();
        if let Some(object) = values.as_object_mut() {
            object.insert("auth_totp_enforce".to_owned(), Json::Bool(enforced));
        }
        Ok(values)
    }

    /// Ticking the box picks Employees only; clearing it clears the policy.
    #[api(private)]
    async fn onchange_auth_totp_enforce(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = (environment, records);
        let values = ComputeArguments::values(&arguments);
        let enforce = values.get("auth_totp_enforce") == Some(&Json::Bool(true));
        let policy = values
            .get("auth_totp_policy")
            .and_then(Json::as_str)
            .filter(|policy| !policy.is_empty());
        Ok(match (enforce, policy) {
            (true, Some(_)) => json!({}),
            (true, None) => json!({ "auth_totp_policy": TotpMailPolicy::EMPLOYEES }),
            (false, _) => json!({ "auth_totp_policy": false }),
        })
    }
}
