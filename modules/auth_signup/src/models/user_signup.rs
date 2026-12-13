use crisol_macros::{extend, methods};
use crisol_module_base::models::User;
use crisol_orm::{Environment, NextMethod, OrmError, RecordSet};
use serde_json::Value as Json;

use crate::services::{SignupAccounts, SignupInvitations};

#[extend(model = User::NAME)]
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
    #[api(write)]
    async fn action_reset_password(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        SignupInvitations::send(environment, records.ids()).await
    }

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

    #[api(private)]
    async fn signup_retrieve_info(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        SignupAccounts::info(environment, &Self::text(&arguments, "token")).await
    }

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
