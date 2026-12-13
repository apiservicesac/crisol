use chrono::Utc;
use crisol_core::{CodeTerm, CrisolError, FieldValues, Value};
use crisol_module_base::models::{BaseGroups, Company, User, WindowAction};
use crisol_module_base::services::{
    ActionResponse, ConfigParameters, DisplayNotification, IdentityCheck,
};
use crisol_orm::{Environment, OrmError, RecordSet};
use crisol_security::UserContextLoader;
use serde_json::{Value as Json, json};

use super::{Base32, Totp, TotpLogin, TotpProvisioning, TotpSecret, TrustedDevices};
use crate::AuthTotpModule;
use crate::models::{TotpWizard, UserTotp};

pub struct TotpActivation;

impl TotpActivation {
    pub const ONLY_YOURSELF: CodeTerm = CodeTerm::new(
        AuthTotpModule::NAME,
        "Two-factor authentication can only be enabled for yourself",
        file!(),
    );
    pub const ALREADY_ENABLED: CodeTerm = CodeTerm::new(
        AuthTotpModule::NAME,
        "Two-factor authentication already enabled",
        file!(),
    );
    pub const ACTIVATION_TITLE: CodeTerm = CodeTerm::new(
        AuthTotpModule::NAME,
        "Two-Factor Authentication Activation",
        file!(),
    );
    pub const NUMBERS_ONLY: CodeTerm = CodeTerm::new(
        AuthTotpModule::NAME,
        "The verification code should only contain numbers",
        file!(),
    );
    pub const ENABLED: CodeTerm = CodeTerm::new(
        AuthTotpModule::NAME,
        "2-Factor authentication is now enabled.",
        file!(),
    );
    pub const DISABLED: CodeTerm = CodeTerm::new(
        AuthTotpModule::NAME,
        "Two-factor authentication disabled for the following user(s): %s",
        file!(),
    );
    pub const NOT_ALLOWED: CodeTerm = CodeTerm::new(
        AuthTotpModule::NAME,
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
        let user_id = environment.context().user_id().unwrap_or_default();
        if records.ids() != [user_id] {
            return Err(environment.user_error(Self::ONLY_YOURSELF));
        }
        if TotpLogin::secret(environment, user_id).await?.0.is_some() {
            return Err(environment.user_error(Self::ALREADY_ENABLED));
        }
        let secret =
            TotpSecret::generate().map_err(|error| OrmError::Core(CrisolError::Internal(error)))?;
        let wizard = environment
            .create(
                TotpWizard::NAME,
                vec![
                    FieldValues::new()
                        .with("user_id", user_id)
                        .with("secret", secret),
                ],
            )
            .await?;
        Ok(json!({
            "type": WindowAction::NAME,
            "name": environment.translate(&Self::ACTIVATION_TITLE),
            "res_model": TotpWizard::NAME,
            "res_id": wizard.ids()[0],
            "target": "new",
            "views": [[false, "form"]],
            "context": { "dialog_size": "medium" },
        }))
    }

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
                    .browse(User::NAME, vec![user_id])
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
        let issuer = match ConfigParameters::configured_base_url(environment).await? {
            Some(base_url) => Self::host(&base_url),
            None => match user.get("company_id").and_then(Value::as_integer) {
                Some(company_id) => environment
                    .display_names(Company::NAME, &[company_id])
                    .await?
                    .remove(&company_id)
                    .unwrap_or_default(),
                None => String::new(),
            },
        };
        Ok(Some(TotpProvisioning::url(&issuer, &login, secret)))
    }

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
            return Err(environment.user_error(Self::NUMBERS_ONLY));
        };
        let (user_id, secret) = Self::wizard_secret(environment, records).await?;
        if environment.context().user_id() != Some(user_id)
            || TotpLogin::secret(environment, user_id).await?.0.is_some()
        {
            return Err(environment.user_error(TotpLogin::WRONG_CODE));
        }
        let counter = Base32::decode(&secret).and_then(|key| {
            Totp::new(key).matches(code, Utc::now().timestamp(), Totp::WINDOW, Totp::TIMESTEP)
        });
        let Some(counter) = counter else {
            return Err(environment.user_error(TotpLogin::WRONG_CODE));
        };
        Self::store_secret(environment, user_id, &secret, counter).await?;
        records.unlink(environment).await?;
        Ok(ActionResponse::Notification(DisplayNotification::success(
            environment.translate(&Self::ENABLED),
        ))
        .into())
    }

    async fn wizard_secret(
        environment: &mut Environment,
        records: &RecordSet,
    ) -> Result<(i64, String), OrmError> {
        let wizards = environment
            .as_superuser(async |environment| {
                records
                    .read(
                        environment,
                        &[TotpWizard::FIELD_USER_ID, TotpWizard::FIELD_SECRET],
                    )
                    .await
            })
            .await;
        let wizard = wizards?.into_iter().next().unwrap_or_default();
        let user_id = wizard
            .get(TotpWizard::FIELD_USER_ID)
            .and_then(Value::as_integer)
            .unwrap_or_default();
        let secret = TotpSecret::compact(
            wizard
                .get(TotpWizard::FIELD_SECRET)
                .and_then(Value::as_text)
                .unwrap_or_default(),
        );
        Ok((user_id, secret))
    }

    async fn store_secret(
        environment: &mut Environment,
        user_id: i64,
        secret: &str,
        counter: u64,
    ) -> Result<(), OrmError> {
        let values = FieldValues::new()
            .with(UserTotp::FIELD_TOTP_SECRET, secret)
            .with(
                UserTotp::FIELD_TOTP_LAST_COUNTER,
                i64::try_from(counter).unwrap_or(i64::MAX),
            );
        environment
            .as_superuser(async |environment| {
                environment
                    .browse(User::NAME, vec![user_id])
                    .write(environment, values)
                    .await
            })
            .await
    }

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
        let user_id = environment.context().user_id().unwrap_or_default();
        if records.ids() != [user_id] && !Self::is_admin(environment, user_id).await? {
            return Err(environment.user_error(Self::NOT_ALLOWED));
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
                environment.display_names(User::NAME, records.ids()).await
            })
            .await?;
        let names: Vec<String> = names.into_values().collect();
        Ok(ActionResponse::Notification(DisplayNotification::warning(
            environment
                .translate(&Self::DISABLED)
                .replace("%s", &names.join(", ")),
        ))
        .into())
    }

    async fn is_admin(environment: &mut Environment, user_id: i64) -> Result<bool, OrmError> {
        let context = environment
            .as_superuser(async |environment| UserContextLoader::load(environment, user_id).await)
            .await;
        Ok(context.is_ok_and(|context| context.has_group(&BaseGroups::ACCESS_RIGHTS)))
    }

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
}
