use chrono::Utc;
use crisol_core::{CodeTerm, CrisolError, FieldValues, Value};
use crisol_module_base::services::{ConfigParameters, IdentityCheck};
use crisol_orm::{Environment, OrmError, RecordSet};
use crisol_security::UserContextLoader;
use serde_json::{Value as Json, json};

use super::{Base32, Totp, TotpLogin, TotpProvisioning, TotpSecret, TrustedDevices};

/// Turning two-factor authentication on and off (Odoo's
/// `action_totp_enable_wizard`, `auth_totp.wizard.enable` and
/// `action_totp_disable`), both behind the identity check.
pub struct TotpActivation;

impl TotpActivation {
    pub const USER_MODEL: &'static str = "res.users";
    pub const WIZARD_MODEL: &'static str = "auth_totp.wizard";
    pub const ADMIN_GROUP: &'static str = "base.group_erp_manager";
    pub const BASE_URL_PARAMETER: &'static str = "web.base.url";
    pub const ONLY_YOURSELF: CodeTerm = CodeTerm::new(
        "auth_totp",
        "Two-factor authentication can only be enabled for yourself",
        file!(),
    );
    pub const ALREADY_ENABLED: CodeTerm = CodeTerm::new(
        "auth_totp",
        "Two-factor authentication already enabled",
        file!(),
    );
    pub const ACTIVATION_TITLE: CodeTerm =
        CodeTerm::new("auth_totp", "Two-Factor Authentication Activation", file!());
    pub const NUMBERS_ONLY: CodeTerm = CodeTerm::new(
        "auth_totp",
        "The verification code should only contain numbers",
        file!(),
    );
    pub const ENABLED: CodeTerm = CodeTerm::new(
        "auth_totp",
        "2-Factor authentication is now enabled.",
        file!(),
    );
    pub const DISABLED: CodeTerm = CodeTerm::new(
        "auth_totp",
        "Two-factor authentication disabled for the following user(s): %s",
        file!(),
    );
    pub const NOT_ALLOWED: CodeTerm = CodeTerm::new(
        "auth_totp",
        "Only administrators may disable two-factor authentication for other users.",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 7] = [
        Self::ONLY_YOURSELF,
        Self::ALREADY_ENABLED,
        Self::ACTIVATION_TITLE,
        Self::NUMBERS_ONLY,
        Self::ENABLED,
        Self::DISABLED,
        Self::NOT_ALLOWED,
    ];

    /// Enable 2FA: after the identity check, the activation dialog with a
    /// new secret.
    pub async fn open_wizard(
        environment: &mut Environment,
        records: &RecordSet,
        arguments: &Json,
    ) -> Result<Json, OrmError> {
        if let Some(check) =
            IdentityCheck::require(environment, records, "action_totp_enable_wizard", arguments)
                .await?
        {
            return Ok(check);
        }
        let user_id = environment.user_id().unwrap_or_default();
        if records.ids() != [user_id] {
            return Err(Self::refused(environment, Self::ONLY_YOURSELF));
        }
        if TotpLogin::secret(environment, user_id).await?.0.is_some() {
            return Err(Self::refused(environment, Self::ALREADY_ENABLED));
        }
        let secret = TotpSecret::generate()
            .map_err(|error| OrmError::Core(CrisolError::Validation(error)))?;
        let wizard = environment
            .create(
                Self::WIZARD_MODEL,
                vec![
                    FieldValues::new()
                        .with("user_id", user_id)
                        .with("secret", secret),
                ],
            )
            .await?;
        Ok(json!({
            "type": "ir.actions.act_window",
            "name": environment.translate(&Self::ACTIVATION_TITLE),
            "res_model": Self::WIZARD_MODEL,
            "res_id": wizard.ids()[0],
            "target": "new",
            "views": [[false, "form"]],
            "context": { "dialog_size": "medium" },
        }))
    }

    /// The `otpauth://` URL of a wizard's secret: the issuer is the
    /// server's host (`web.base.url`), else the user's company.
    pub async fn url(
        environment: &mut Environment,
        wizard: &Json,
    ) -> Result<Option<String>, OrmError> {
        let (Some(user_id), Some(secret)) = (
            wizard.get("user_id").and_then(Json::as_i64),
            wizard
                .get("secret")
                .and_then(Json::as_str)
                .filter(|secret| !secret.is_empty()),
        ) else {
            return Ok(None);
        };
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Self::USER_MODEL, vec![user_id])
                    .read(environment, &["login", "company_id"])
                    .await
            })
            .await;
        let user = rows?.into_iter().next().unwrap_or_default();
        let login = user
            .get("login")
            .and_then(Value::as_text)
            .unwrap_or_default()
            .to_owned();
        let issuer = match ConfigParameters::get_str(environment, Self::BASE_URL_PARAMETER).await? {
            Some(base_url) => Self::host(&base_url),
            None => match user.get("company_id").and_then(Value::as_integer) {
                Some(company_id) => environment
                    .display_names("res.company", &[company_id])
                    .await?
                    .remove(&company_id)
                    .unwrap_or_default(),
                None => String::new(),
            },
        };
        Ok(Some(TotpProvisioning::url(&issuer, &login, secret)))
    }

    /// Checks the code against the wizard's secret and enables it.
    pub async fn enable(
        environment: &mut Environment,
        records: &RecordSet,
        arguments: &Json,
    ) -> Result<Json, OrmError> {
        let code = arguments
            .get("code")
            .and_then(Json::as_str)
            .unwrap_or_default();
        let Some(code) = TotpLogin::parse_code(code) else {
            return Err(Self::refused(environment, Self::NUMBERS_ONLY));
        };
        let wizards = environment
            .as_superuser(async |environment| {
                records.read(environment, &["user_id", "secret"]).await
            })
            .await;
        let wizard = wizards?.into_iter().next().unwrap_or_default();
        let user_id = wizard
            .get("user_id")
            .and_then(Value::as_integer)
            .unwrap_or_default();
        let secret = TotpSecret::compact(
            wizard
                .get("secret")
                .and_then(Value::as_text)
                .unwrap_or_default(),
        );
        if environment.user_id() != Some(user_id)
            || TotpLogin::secret(environment, user_id).await?.0.is_some()
        {
            return Err(Self::refused(environment, TotpLogin::WRONG_CODE));
        }
        let counter = Base32::decode(&secret).and_then(|key| {
            Totp::new(key).matches(code, Utc::now().timestamp(), Totp::WINDOW, Totp::TIMESTEP)
        });
        let Some(counter) = counter else {
            return Err(Self::refused(environment, TotpLogin::WRONG_CODE));
        };
        let written = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Self::USER_MODEL, vec![user_id])
                    .write(
                        environment,
                        FieldValues::new()
                            .with("totp_secret", secret.as_str())
                            .with(
                                "totp_last_counter",
                                i64::try_from(counter).unwrap_or(i64::MAX),
                            ),
                    )
                    .await
            })
            .await;
        written?;
        records.unlink(environment).await?;
        Ok(json!({
            "type": "ir.actions.client",
            "tag": "display_notification",
            "params": {"type": "success", "message": environment.translate(&Self::ENABLED), "sticky": false},
        }))
    }

    /// Disable: the user's own second factor, or anyone's for
    /// administrators (who may have to when a user lost their phone). Their
    /// trusted browsers are forgotten too.
    pub async fn disable(
        environment: &mut Environment,
        records: &RecordSet,
        arguments: &Json,
    ) -> Result<Json, OrmError> {
        if let Some(check) =
            IdentityCheck::require(environment, records, "action_totp_disable", arguments).await?
        {
            return Ok(check);
        }
        let user_id = environment.user_id().unwrap_or_default();
        if records.ids() != [user_id] && !Self::is_admin(environment, user_id).await? {
            return Err(Self::refused(environment, Self::NOT_ALLOWED));
        }
        TrustedDevices::revoke(environment, records.ids()).await?;
        let names = environment
            .as_superuser(async |environment| {
                records
                    .write(
                        environment,
                        FieldValues::new()
                            .with("totp_secret", Value::Null)
                            .with("totp_last_counter", Value::Null),
                    )
                    .await?;
                environment
                    .display_names(Self::USER_MODEL, records.ids())
                    .await
            })
            .await?;
        let names: Vec<String> = names.into_values().collect();
        Ok(json!({
            "type": "ir.actions.client",
            "tag": "display_notification",
            "params": {
                "type": "warning",
                "message": environment.translate(&Self::DISABLED).replace("%s", &names.join(", ")),
                "sticky": false,
            },
        }))
    }

    async fn is_admin(environment: &mut Environment, user_id: i64) -> Result<bool, OrmError> {
        let context = environment
            .as_superuser(async |environment| UserContextLoader::load(environment, user_id).await)
            .await;
        Ok(context.is_ok_and(|context| context.has_group(Self::ADMIN_GROUP)))
    }

    /// `https://erp.example.com:8069/` → `erp.example.com`.
    fn host(base_url: &str) -> String {
        let without_scheme = base_url
            .split_once("://")
            .map_or(base_url, |(_, rest)| rest);
        without_scheme
            .split(['/', ':'])
            .next()
            .unwrap_or_default()
            .to_owned()
    }

    fn refused(environment: &Environment, term: CodeTerm) -> OrmError {
        OrmError::Core(CrisolError::Validation(environment.translate(&term)))
    }
}
