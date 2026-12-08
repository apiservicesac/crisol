use crisol_core::{CodeTerm, CrisolError, Value};
use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};
use crisol_security::Authenticator;
use serde_json::{Value as Json, json};

use crate::models::{FormOnlyValue, InstalledModule, User};
use crate::services::IdentityCheck;

/// `change.password.own`: Change Password of the user's preferences, Odoo
/// 19's: the new password twice, sent with the button and never stored.
#[model(
    name = "change.password.own",
    description = "User, change own password wizard",
    transient
)]
pub struct OwnPasswordChange {
    pub id: i64,
    #[field(
        string = "New Password",
        help = "The password the user logs in with from now on",
        compute = FormOnlyValue,
        inverse = FormOnlyValue,
        depends = ["id"]
    )]
    pub new_password: Option<String>,
    #[field(
        string = "New Password (Confirmation)",
        help = "The new password again",
        compute = FormOnlyValue,
        inverse = FormOnlyValue,
        depends = ["id"]
    )]
    pub confirm_password: Option<String>,
}

#[methods]
impl OwnPasswordChange {
    pub const MISMATCH: CodeTerm = CodeTerm::new(
        "base",
        "The new password and its confirmation must be identical.",
        file!(),
    );
    pub const EMPTY: CodeTerm = CodeTerm::new(
        "base",
        "Setting empty passwords is not allowed for security reasons!",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 2] = [Self::MISMATCH, Self::EMPTY];

    /// Change Password: after the identity check, sets the user's password
    /// and reloads the page
    #[api(write)]
    async fn change_password(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let text = |name: &str| {
            arguments
                .get(name)
                .and_then(Json::as_str)
                .unwrap_or_default()
        };
        let (new_password, confirmation) = (text("new_password"), text("confirm_password"));
        if new_password.is_empty() {
            return Err(Self::refused(Self::EMPTY));
        }
        if new_password != confirmation {
            return Err(Self::refused(Self::MISMATCH));
        }
        if let Some(check) =
            IdentityCheck::require(environment, &records, "change_password", &arguments).await?
        {
            return Ok(check);
        }
        let user_id = environment.context().user_id().unwrap_or_default();
        let changed = environment
            .as_superuser(async |environment| {
                Self::set_password(environment, user_id, new_password).await
            })
            .await;
        changed?;
        records.unlink(environment).await?;
        Ok(json!({ "type": "ir.actions.client", "tag": InstalledModule::RELOAD }))
    }
}

impl OwnPasswordChange {
    /// Sets the password of a user, as the superuser: users may not write
    /// their password hash themselves.
    async fn set_password(
        environment: &mut Environment,
        user_id: i64,
        password: &str,
    ) -> Result<(), OrmError> {
        let login = environment
            .browse(User::NAME, vec![user_id])
            .read(environment, &["login"])
            .await?
            .first()
            .and_then(|row| row.get("login").and_then(Value::as_text))
            .unwrap_or_default()
            .to_owned();
        Authenticator::set_password(environment, &login, password)
            .await
            .map_err(|error| OrmError::Core(CrisolError::Validation(error.to_string())))
    }

    fn refused(term: CodeTerm) -> OrmError {
        OrmError::Core(CrisolError::Validation(term.source.to_owned()))
    }
}
