use crisol_core::{CodeTerm, CrisolError, DomainParser, Value};
use crisol_orm::{ComputeArguments, Environment, OrmError, SearchOptions};
use crisol_security::Authenticator;
use serde_json::{Value as Json, json};

use super::{SignupInvitations, SignupTokens};

/// What the signup page does with a token: show whose account it opens,
/// set its password, or email a new link from a login.
pub struct SignupAccounts;

impl SignupAccounts {
    pub const USER_MODEL: &'static str = "res.users";
    pub const NEW: &'static str = "new";
    pub const ACTIVE: &'static str = "active";
    pub const INVALID_TOKEN: CodeTerm = CodeTerm::new(
        "auth_signup",
        "Signup token '%s' is not valid or expired",
        "modules/auth_signup/src/services/signup_accounts.rs",
    );

    /// `res.users.state`: never connected until the first login.
    pub fn states(arguments: &Json) -> Json {
        Json::Array(
            ComputeArguments::records(arguments)
                .iter()
                .map(|record| {
                    let logged_in = record
                        .get("login_date")
                        .is_some_and(|date| !matches!(date, Json::Null | Json::Bool(false)));
                    Json::from(if logged_in { Self::ACTIVE } else { Self::NEW })
                })
                .collect(),
        )
    }

    pub async fn info(environment: &mut Environment, token: &str) -> Result<Json, OrmError> {
        let Some(user) = Self::user_of_token(environment, token).await? else {
            return Ok(Json::Bool(false));
        };
        Ok(json!({
            "token": token,
            "name": user.get("name").map(Value::to_json),
            "login": user.get("login").map(Value::to_json),
        }))
    }

    /// Sets the password and spends the token; answers the login.
    pub async fn signup(
        environment: &mut Environment,
        token: &str,
        password: &str,
    ) -> Result<String, OrmError> {
        let Some(user) = Self::user_of_token(environment, token).await? else {
            return Err(
                CrisolError::Validation(Self::INVALID_TOKEN.source.replace("%s", token)).into(),
            );
        };
        let login = user
            .get("login")
            .and_then(Value::as_text)
            .unwrap_or_default()
            .to_owned();
        let changed = environment
            .as_superuser(async |environment| {
                Authenticator::set_password(environment, &login, password).await
            })
            .await;
        changed.map_err(|error| CrisolError::Validation(error.to_string()))?;
        if let Some(partner_id) = user.get("partner_id").and_then(Value::as_integer) {
            SignupTokens::clear(environment, partner_id).await?;
        }
        Ok(login)
    }

    /// Emails a reset link to the active user whose login or email this is;
    /// unknown logins do nothing and a link that cannot be sent is only
    /// logged, so the page tells nobody who has an account.
    pub async fn reset_password(
        environment: &mut Environment,
        login: &str,
    ) -> Result<(), OrmError> {
        let login = login.trim();
        if login.is_empty() {
            return Ok(());
        }
        let pattern = login
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_");
        let domain = DomainParser::parse(&json!([
            "|",
            ["login", "=", login],
            ["email", "=ilike", pattern]
        ]))?;
        let users = environment
            .as_superuser(async |environment| {
                environment
                    .search(Self::USER_MODEL, &domain, &SearchOptions::new().limit(2))
                    .await
            })
            .await;
        let users = users?;
        if users.len() != 1 {
            return Ok(());
        }
        if let Err(error) = SignupInvitations::send(environment, users.ids()).await {
            tracing::warn!(%error, "a password reset link could not be sent");
        }
        Ok(())
    }

    async fn user_of_token(
        environment: &mut Environment,
        token: &str,
    ) -> Result<Option<crisol_core::FieldValues>, OrmError> {
        let Some(partner_id) = SignupTokens::partner(environment, token).await? else {
            return Ok(None);
        };
        let domain = DomainParser::parse(&json!([["partner_id", "=", partner_id]]))?;
        let users = environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        Self::USER_MODEL,
                        &domain,
                        &["name", "login", "partner_id"],
                        &SearchOptions::new().limit(1),
                    )
                    .await
            })
            .await;
        Ok(users?.into_iter().next())
    }
}
