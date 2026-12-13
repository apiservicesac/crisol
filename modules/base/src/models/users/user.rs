use chrono::{DateTime, Utc};
use crisol_core::typed::{Html, Many2many, Many2one, One2many};
use crisol_core::{CodeTerm, FieldValues, UserMessage, Value};
use crisol_macros::{methods, model};
use crisol_orm::{Environment, Operation, OrmError, RecordSet};
use crisol_security::Grant;
use serde_json::{Value as Json, json};

use crate::models::{
    ApiKey, ApiKeyDescription, Company, Device, Group, OwnPasswordChange, Partner, UserSettings,
    WindowAction,
};
use crate::services::{DeviceRevocation, IdentityCheck, UserInvitations};

#[model(
    name = "res.users",
    description = "User",
    company = "company_id",
    order = "name, login",
    unique = "login",
    unique = "partner_id",
    owner = "id",
    inherits = "res.partner:partner_id"
)]
pub struct User {
    pub id: i64,
    #[field(string = "Login", help = "Used to log into the system", required)]
    pub login: String,
    #[field(
        string = "Password hash",
        help = "Argon2 hash of the password",
        sensitive,
        readonly
    )]
    pub password_hash: Option<String>,
    #[field(help = "Archived users cannot log in", default = true)]
    pub active: bool,
    #[field(
        string = "Related Partner",
        help = "Partner-related data of the user",
        index
    )]
    pub partner_id: Many2one<Partner>,
    #[field(
        string = "Company",
        help = "The default company for this user.",
        required,
        default = company()
    )]
    pub company_id: Many2one<Company>,
    #[field(
        string = "Companies",
        help = "Companies whose records the user may see",
        relation = "res_company_users_rel",
        column = "user_id",
        comodel_column = "company_id"
    )]
    pub company_ids: Many2many<Company>,
    #[field(
        string = "Groups",
        help = "Groups explicitly assigned to the user",
        relation = "res_groups_users_rel",
        column = "uid",
        comodel_column = "gid"
    )]
    pub group_ids: Many2many<Group>,
    #[field(
        string = "Email Signature",
        help = "Signature added to the emails the user sends"
    )]
    pub signature: Option<Html>,
    #[field(
        string = "Latest Login",
        help = "When the user last logged in",
        readonly
    )]
    pub login_date: Option<DateTime<Utc>>,
    #[field(
        string = "User devices",
        help = "Browsers and apps the user is logged in with",
        inverse = "user_id"
    )]
    pub device_ids: One2many<Device>,
    #[field(
        string = "API Keys",
        help = "Keys the user's programs log in with",
        inverse = "user_id"
    )]
    pub api_key_ids: One2many<ApiKey>,
    #[field(string = "Settings", readonly)]
    pub res_users_settings_id: Option<Many2one<UserSettings>>,
}

#[methods]
impl User {
    pub const PREFERENCES_VIEW: &'static str = "base.view_users_form_simple_modif";
    pub const SEE_AS_TAG: &'static str = "see_as_user";
    pub const COMPANY_NOT_ALLOWED: CodeTerm = CodeTerm::new(
        "base",
        "The chosen company is not in the allowed companies for this user",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 1] = [Self::COMPANY_NOT_ALLOWED];

    #[constraint(fields = ["company_id", "company_ids"])]
    fn check_company(records: &[FieldValues]) -> Result<(), UserMessage> {
        let outside = records.iter().any(|record| {
            let company_id = record.get("company_id").and_then(Value::as_integer);
            match (company_id, record.get("company_ids")) {
                (Some(company_id), Some(Value::Ids(allowed))) => {
                    !allowed.is_empty() && !allowed.contains(&company_id)
                }
                _ => false,
            }
        });
        if outside {
            return Err(UserMessage::new(Self::COMPANY_NOT_ALLOWED));
        }
        Ok(())
    }

    #[api(read)]
    async fn action_get(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = (records, arguments);
        Ok(json!({
            "type": WindowAction::NAME,
            "res_model": Self::NAME,
            "res_id": environment.context().user_id(),
            "target": "new",
            "views": [[Self::PREFERENCES_VIEW, "form"]],
        }))
    }

    #[api(read)]
    async fn action_see_as(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        environment
            .ensure_operation(Grant::NAME, &Operation::Read, &[])
            .await?;
        tracing::info!(
            user_id = environment.context().user_id(),
            seen_as = ?records.ids(),
            "simulation of another user started"
        );
        let user = records
            .read(environment, &["name"])
            .await?
            .into_iter()
            .next()
            .unwrap_or_default();
        Ok(json!({
            "type": "ir.actions.client",
            "tag": Self::SEE_AS_TAG,
            "params": {
                "user_id": records.ids().first().copied().unwrap_or_default(),
                "name": user.get("name").and_then(Value::as_text).unwrap_or_default(),
            },
        }))
    }

    #[api(write)]
    async fn preference_save(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = (environment, records, arguments);
        Ok(json!({ "type": "ir.actions.client", "tag": "reload" }))
    }

    #[api(write)]
    async fn preference_change_password(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        if let Some(check) = IdentityCheck::require(
            environment,
            &records,
            "preference_change_password",
            &arguments,
        )
        .await?
        {
            return Ok(check);
        }
        Ok(json!({
            "type": WindowAction::NAME,
            "res_model": OwnPasswordChange::NAME,
            "target": "new",
            "views": [[false, "form"]],
        }))
    }

    #[api(write)]
    async fn web_create_users(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let emails = UserInvitations::emails(&arguments);
        Ok(json!(UserInvitations::create(environment, &emails).await?))
    }

    #[api(write)]
    async fn action_revoke_all_devices(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        if let Some(check) = IdentityCheck::require(
            environment,
            &records,
            "action_revoke_all_devices",
            &arguments,
        )
        .await?
        {
            return Ok(check);
        }
        let revoked = environment
            .as_superuser(async |environment| {
                DeviceRevocation::revoke_others(environment, records.ids()).await
            })
            .await;
        revoked?;
        Ok(json!({ "type": "ir.actions.client", "tag": "reload" }))
    }

    #[api(write)]
    async fn api_key_wizard(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        if let Some(check) =
            IdentityCheck::require(environment, &records, "api_key_wizard", &arguments).await?
        {
            return Ok(check);
        }
        Ok(json!({
            "type": WindowAction::NAME,
            "res_model": ApiKeyDescription::NAME,
            "target": "new",
            "views": [[false, "form"]],
        }))
    }
}
