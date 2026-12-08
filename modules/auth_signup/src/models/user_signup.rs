use crisol_macros::{extend, methods};
use crisol_orm::{Environment, NextMethod, OrmError, RecordSet};
use serde_json::Value as Json;

use crate::services::{SignupAccounts, SignupInvitations};

/// Whether a user ever logged in (Odoo's `res.users.state` of
/// `auth_signup`), and the invitation and password reset emails.
#[extend(model = "res.users")]
pub struct UserSignup {
    #[field(
        string = "Status",
        selection = [("new", "Never Connected"), ("active", "Confirmed")],
        compute = "compute_signup_state",
        depends = ["login_date"]
    )]
    pub state: Option<String>,
}

#[methods]
impl UserSignup {
    /// Send Password Reset Instructions / Send an Invitation Email: a
    /// signup link by email, a reset for users who logged in already and an
    /// invitation for the others.
    #[api(write)]
    async fn action_reset_password(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        SignupInvitations::send(environment, records.ids()).await
    }

    /// Invite New Users also emails them their invitation.
    #[override_of("web_create_users")]
    async fn web_create_users(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
        next: NextMethod,
    ) -> Result<Json, OrmError> {
        let created = next.call(environment, records, arguments).await?;
        let ids: Vec<i64> = created
            .as_array()
            .map(|ids| ids.iter().filter_map(Json::as_i64).collect())
            .unwrap_or_default();
        SignupInvitations::send(environment, &ids).await?;
        Ok(created)
    }

    /// What the signup page shows for a token (`{"token"}`): the name and
    /// login, or `false` when the link is invalid or expired (Odoo's
    /// `_signup_retrieve_info`). Called by the signup routes, without a session.
    #[api(private)]
    async fn signup_retrieve_info(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        SignupAccounts::info(environment, &Self::text(&arguments, "token")).await
    }

    /// Sets the password of the user of a valid token (`{"token",
    /// "password"}`) and spends the token; answers the login (Odoo's
    /// `signup`). Called by the signup routes, without a session.
    #[api(private)]
    async fn signup(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let login = SignupAccounts::signup(
            environment,
            &Self::text(&arguments, "token"),
            &Self::text(&arguments, "password"),
        )
        .await?;
        Ok(Json::String(login))
    }

    /// Emails a password reset link to the user of a login or an email
    /// (`{"login"}`), Odoo's `reset_password` of the login page.
    #[api(private)]
    async fn reset_password(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        SignupAccounts::reset_password(environment, &Self::text(&arguments, "login")).await?;
        Ok(Json::Bool(true))
    }

    #[api(private)]
    async fn compute_signup_state(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = (environment, records);
        Ok(SignupAccounts::states(&arguments))
    }
}

impl UserSignup {
    fn text(arguments: &Json, key: &str) -> String {
        arguments
            .get(key)
            .and_then(Json::as_str)
            .unwrap_or_default()
            .to_owned()
    }
}
