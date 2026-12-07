use chrono::{DateTime, Utc};
use crisol_core::typed::{Html, Many2many, Many2one, One2many};
use crisol_core::{CodeTerm, CrisolError, FieldValues, Value};
use crisol_macros::{methods, model};
use crisol_orm::{Environment, Operation, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use crate::models::{
    ApiKey, ApiKeyDescription, AuditEntry, Company, Device, Group, OwnPasswordChange, Partner,
};
use crate::services::{DeviceRevocation, IdentityCheck, UserInvitations};

/// `res.users`: people who log in. Like Odoo, a user is a contact
/// (delegation to `res.partner`): name, email, language, timezone and
/// image live on the contact. The password hash never leaves the server.
#[model(
    name = "res.users",
    description = "User",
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
}

#[methods]
impl User {
    /// The form of the user's own preferences (Odoo's `view_users_form_simple_modif`).
    pub const PREFERENCES_VIEW: &'static str = "base.view_users_form_simple_modif";
    /// The client action showing the application as another user.
    pub const SEE_AS_TAG: &'static str = "see_as_user";
    /// Who may see as another user: readers of permissions.
    pub const GRANT_MODEL: &'static str = "crisol.grant";
    pub const COMPANY_NOT_ALLOWED: CodeTerm = CodeTerm::new(
        "base",
        "The chosen company is not in the allowed companies for this user",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 1] = [Self::COMPANY_NOT_ALLOWED];

    /// Odoo's `_check_company`: the current company is one of the user's
    /// allowed companies (users without any keep their single company).
    #[constraint(fields = ["company_id", "company_ids"])]
    fn check_company(records: &[FieldValues]) -> Result<(), CrisolError> {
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
            return Err(CrisolError::Validation(
                Self::COMPANY_NOT_ALLOWED.source.to_owned(),
            ));
        }
        Ok(())
    }

    /// My Preferences: the current user's preferences in a dialog (Odoo's
    /// `action_get`, which reads `base.action_res_users_my`)
    #[api(read)]
    async fn action_get(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = (records, arguments);
        Ok(json!({
            "type": "ir.actions.act_window",
            "res_model": Self::NAME,
            "res_id": environment.user_id(),
            "target": "new",
            "views": [[Self::PREFERENCES_VIEW, "form"]],
        }))
    }

    /// See as this user: the web client shows the whole application as the
    /// user (`X-Crisol-Simulate-User`), for readers of `crisol.grant`
    #[api(read)]
    async fn action_see_as(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        environment
            .ensure_operation(Self::GRANT_MODEL, Operation::READ, &[])
            .await?;
        // Who looked as whom stays in the audit log.
        let mut entry = FieldValues::new()
            .with("model", Self::NAME)
            .with("record_ids", Value::Json(json!(records.ids())))
            .with("operation", "simulate");
        if let Some(user_id) = environment.user_id() {
            entry.insert("user_id", Value::Integer(user_id));
        }
        let logged = environment
            .as_superuser(async |environment| {
                environment.create(AuditEntry::NAME, vec![entry]).await
            })
            .await;
        logged?;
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

    /// Update Preferences: the page reloads in the new language and timezone
    #[api(write)]
    async fn preference_save(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = (environment, records, arguments);
        Ok(json!({ "type": "ir.actions.client", "tag": "reload" }))
    }

    /// Change password: after the identity check, the dialog asking for the
    /// new password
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
            "type": "ir.actions.act_window",
            "res_model": OwnPasswordChange::NAME,
            "target": "new",
            "views": [[false, "form"]],
        }))
    }

    /// Invite New Users of General Settings (`{"emails": [..]}`): creates a
    /// user per address and answers their ids (Odoo's `web_create_users`).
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

    /// Log out from all devices: after the identity check, every session of
    /// the user ends but this one, and the page reloads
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

    /// Add API Key: after the identity check, the New API Key dialog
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
            "type": "ir.actions.act_window",
            "res_model": ApiKeyDescription::NAME,
            "target": "new",
            "views": [[false, "form"]],
        }))
    }
}
