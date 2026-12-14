use crisol_core::{CodeTerm, Domain, Value};
use crisol_orm::{Environment, OrmError, RecordSet, SearchOptions};
use crisol_security::Authenticator;
use serde_json::{Value as Json, json};

use super::DeviceRevocation;
use crate::BaseModule;
use crate::models::{Device, User};

pub struct PasswordReset;

impl PasswordReset {
    pub const NOTHING: CodeTerm = CodeTerm::new(
        BaseModule::NAME,
        "Write the new password of at least one user.",
        file!(),
    );

    pub fn from_arguments(arguments: &Json) -> Vec<(i64, String)> {
        let passwords = match arguments.get("new_passwords") {
            Some(Json::String(text)) => serde_json::from_str(text).unwrap_or(Json::Null),
            Some(other) => other.clone(),
            None => Json::Null,
        };
        passwords
            .as_object()
            .map(|passwords| {
                passwords
                    .iter()
                    .filter_map(|(user, password)| {
                        let password = password.as_str()?.to_owned();
                        (!password.is_empty()).then_some((user.parse().ok()?, password))
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    pub async fn apply(
        environment: &mut Environment,
        passwords: &[(i64, String)],
    ) -> Result<(), OrmError> {
        if passwords.is_empty() {
            return Err(environment.user_error(Self::NOTHING));
        }
        let user_ids: Vec<i64> = passwords.iter().map(|(user, _)| *user).collect();
        let users = environment
            .browse(User::NAME, user_ids.clone())
            .read(environment, &["login"])
            .await?;
        environment
            .as_superuser(async |environment| {
                for (user_id, password) in passwords {
                    let Some(login) = users
                        .iter()
                        .find(|user| user.get("id").and_then(Value::as_integer) == Some(*user_id))
                        .and_then(|user| user.get("login").and_then(Value::as_text))
                    else {
                        continue;
                    };
                    Authenticator::set_password(environment, login, password).await?;
                }
                let devices = environment
                    .search(
                        Device::NAME,
                        &Domain::is_in("user_id", json!(user_ids)),
                        &SearchOptions::new(),
                    )
                    .await?;
                DeviceRevocation::revoke(
                    environment,
                    &RecordSet::new(Device::NAME, devices.ids().to_vec()),
                )
                .await
            })
            .await
    }
}
