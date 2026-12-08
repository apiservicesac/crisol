use chrono::{Duration, Utc};
use crisol_core::{CodeTerm, CrisolError, FieldValues, Value};
use crisol_orm::{Environment, OrmError, RecordSet};
use crisol_security::Authenticator;
use serde_json::{Value as Json, json};

use crate::models::{IdentityCheckWizard, Session, WindowAction};

/// Odoo's `check_identity`: sensitive actions (API keys) ask for the
/// password again unless it was confirmed in this session in the last ten
/// minutes. They run only in an interactive session, never with an API key.
pub struct IdentityCheck;

impl IdentityCheck {
    pub const VALIDITY_MINUTES: i64 = 10;
    pub const HTTP_ONLY: CodeTerm = CodeTerm::new(
        "base",
        "This method can only be accessed over HTTP",
        file!(),
    );
    pub const WRONG_PASSWORD: CodeTerm = CodeTerm::new(
        "base",
        "Incorrect Password, try again or click on Forgot Password to reset your password.",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 2] = [Self::HTTP_ONLY, Self::WRONG_PASSWORD];

    /// `None` when the identity was checked recently enough to run
    /// `method` on `records`; otherwise the password dialog that runs it
    /// once the password is confirmed.
    pub async fn require(
        environment: &mut Environment,
        records: &RecordSet,
        method: &str,
        arguments: &Json,
    ) -> Result<Option<Json>, OrmError> {
        let session_id = Self::session(environment)?;
        let checked = environment
            .as_superuser(async |environment| Self::checked_recently(environment, session_id).await)
            .await;
        if checked? {
            return Ok(None);
        }
        let request = json!({
            "model": records.model(),
            "ids": records.ids(),
            "method": method,
            "arguments": arguments,
        });
        let wizard = environment
            .as_superuser(async |environment| {
                environment
                    .create(
                        IdentityCheckWizard::NAME,
                        vec![FieldValues::new().with("request", request.to_string())],
                    )
                    .await
            })
            .await;
        Ok(Some(json!({
            "type": WindowAction::NAME,
            "res_model": IdentityCheckWizard::NAME,
            "res_id": wizard?.ids()[0],
            "target": "new",
            "views": [[false, "form"]],
            "context": { "dialog_size": "medium" },
        })))
    }

    /// Checks the user's password and marks the session as checked now.
    pub async fn confirm(environment: &mut Environment, password: &str) -> Result<(), OrmError> {
        let session_id = Self::session(environment)?;
        let user_id = environment.context().user_id().unwrap_or_default();
        Authenticator::verify_password(environment, user_id, password)
            .await
            .map_err(|_| Self::refused(Self::WRONG_PASSWORD))?;

        environment
            .as_superuser(async |environment| {
                environment
                    .browse(Session::NAME, vec![session_id])
                    .write(
                        environment,
                        FieldValues::new().with("identity_checked_at", Value::DateTime(Utc::now())),
                    )
                    .await
            })
            .await
    }

    fn session(environment: &Environment) -> Result<i64, OrmError> {
        environment
            .context()
            .session_id()
            .ok_or_else(|| Self::refused(Self::HTTP_ONLY))
    }

    async fn checked_recently(
        environment: &mut Environment,
        session_id: i64,
    ) -> Result<bool, OrmError> {
        let sessions = environment
            .browse(Session::NAME, vec![session_id])
            .read(environment, &["identity_checked_at"])
            .await?;
        let since = Utc::now() - Duration::minutes(Self::VALIDITY_MINUTES);
        Ok(sessions
            .first()
            .and_then(|session| match session.get("identity_checked_at") {
                Some(Value::DateTime(moment)) => Some(*moment > since),
                _ => None,
            })
            .unwrap_or(false))
    }

    fn refused(term: CodeTerm) -> OrmError {
        OrmError::Core(CrisolError::Validation(term.source.to_owned()))
    }
}
