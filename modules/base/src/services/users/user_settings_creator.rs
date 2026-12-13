use crisol_core::{BoxFuture, Domain, FieldValues, Value};
use crisol_orm::{Environment, ModelSchema, OrmError, RecordObserver, SearchOptions};
use serde_json::json;

use crate::models::{User, UserSettings};

pub struct UserSettingsCreator;

impl UserSettingsCreator {
    pub const LINK_FIELD: &'static str = "res_users_settings_id";
    pub const USER_FIELD: &'static str = "user_id";

    pub async fn create_missing(environment: &mut Environment) -> Result<(), OrmError> {
        let users = environment
            .as_superuser(async |environment| {
                environment
                    .search(
                        User::NAME,
                        &Domain::equal(Self::LINK_FIELD, json!(false)),
                        &SearchOptions::new().include_archived(),
                    )
                    .await
            })
            .await?;
        Self::create_for(environment, users.ids()).await
    }

    pub async fn create_for(
        environment: &mut Environment,
        user_ids: &[i64],
    ) -> Result<(), OrmError> {
        if user_ids.is_empty() {
            return Ok(());
        }
        environment
            .as_superuser(async |environment| {
                let rows = user_ids
                    .iter()
                    .map(|user_id| {
                        FieldValues::new().with(Self::USER_FIELD, Value::Integer(*user_id))
                    })
                    .collect();
                let settings = environment.create(UserSettings::NAME, rows).await?;
                for (user_id, settings_id) in user_ids.iter().zip(settings.ids()) {
                    environment
                        .browse(User::NAME, vec![*user_id])
                        .write(
                            environment,
                            FieldValues::new().with(Self::LINK_FIELD, Value::Integer(*settings_id)),
                        )
                        .await?;
                }
                Ok(())
            })
            .await
    }
}

impl RecordObserver for UserSettingsCreator {
    fn observes(&self, schema: &ModelSchema) -> bool {
        schema.name() == User::NAME
    }

    fn previous_fields(&self, _schema: &ModelSchema) -> Vec<String> {
        Vec::new()
    }

    fn created<'a>(
        &'a self,
        environment: &'a mut Environment,
        _model: &'a str,
        ids: &'a [i64],
        _values: &'a [FieldValues],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::create_for(environment, ids))
    }

    fn written<'a>(
        &'a self,
        _environment: &'a mut Environment,
        _model: &'a str,
        _previous: &'a [FieldValues],
        _values: &'a FieldValues,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async { Ok(()) })
    }

    fn unlinking<'a>(
        &'a self,
        _environment: &'a mut Environment,
        _model: &'a str,
        _ids: &'a [i64],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async { Ok(()) })
    }
}
