use crisol_core::{BoxFuture, CodeTerm, FieldValues, Value};
use crisol_module_base::models::User;
use crisol_orm::{Environment, ModelSchema, OrmError, RecordObserver};

use super::{CurrentPartner, EmailLayout, FollowerSubscriptions, MessagePoster, PostedMessage};
use crate::models::{Activity, ActivityType};

/// What happens when an activity is planned or given to someone else (Odoo's
/// `mail.activity` `create` and `write`): the assignee follows the record
/// and, when someone else assigned it, is told in their inbox or by email.
pub struct ActivityObserver;

impl ActivityObserver {
    pub const ASSIGNED: CodeTerm = CodeTerm::new(
        "mail",
        "%(user)s has just assigned you the following activity:",
        "modules/mail/src/services/activity_observer.rs",
    );

    async fn assigned(environment: &mut Environment, ids: &[i64]) -> Result<(), OrmError> {
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Activity::NAME, ids.to_vec())
                    .read(
                        environment,
                        &[
                            "res_model",
                            "res_id",
                            "user_id",
                            "summary",
                            "activity_type_id",
                        ],
                    )
                    .await
            })
            .await;
        let current_user = environment.context().user_id();
        for row in rows? {
            let (Some(model), Some(res_id), Some(user_id)) = (
                row.get("res_model")
                    .and_then(Value::as_text)
                    .map(str::to_owned),
                row.get("res_id").and_then(Value::as_integer),
                row.get("user_id").and_then(Value::as_integer),
            ) else {
                continue;
            };
            if environment.registry().model(&model).is_err() {
                continue;
            }
            let Some(partner_id) = CurrentPartner::of_user(environment, user_id).await? else {
                continue;
            };
            FollowerSubscriptions::subscribe(environment, &model, &[res_id], &[partner_id], None)
                .await?;
            if current_user.is_none() || current_user == Some(user_id) {
                continue;
            }
            let body = Self::body(environment, &row).await?;
            let posted = PostedMessage::note(&body)
                .message_type(PostedMessage::USER_NOTIFICATION)
                .to_partners_only(vec![partner_id]);
            MessagePoster::post(environment, &model, res_id, &posted).await?;
        }
        Ok(())
    }

    async fn body(
        environment: &mut Environment,
        activity: &FieldValues,
    ) -> Result<String, OrmError> {
        let assigner = match environment.context().user_id() {
            Some(user_id) => environment
                .display_names(User::NAME, &[user_id])
                .await?
                .remove(&user_id)
                .unwrap_or_default(),
            None => String::new(),
        };
        let type_name = match activity.get("activity_type_id").and_then(Value::as_integer) {
            Some(type_id) => environment
                .display_names(ActivityType::NAME, &[type_id])
                .await?
                .remove(&type_id)
                .unwrap_or_default(),
            None => String::new(),
        };
        let summary = activity
            .get("summary")
            .and_then(Value::as_text)
            .unwrap_or_default();
        let headline = environment
            .translate(&Self::ASSIGNED)
            .replace("%(user)s", &assigner);
        let detail = if summary.is_empty() {
            type_name
        } else {
            format!("{type_name}: {summary}")
        };
        Ok(format!(
            "<p>{}</p><p><b>{}</b></p>",
            EmailLayout::escape(&headline),
            EmailLayout::escape(&detail)
        ))
    }
}

impl RecordObserver for ActivityObserver {
    fn observes(&self, schema: &ModelSchema) -> bool {
        schema.name == Activity::NAME
    }

    fn previous_fields(&self, schema: &ModelSchema) -> Vec<String> {
        let _ = schema;
        vec!["user_id".to_owned()]
    }

    fn created<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
        _values: &'a [FieldValues],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = model;
        Box::pin(Self::assigned(environment, ids))
    }

    fn written<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        previous: &'a [FieldValues],
        values: &'a FieldValues,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = model;
        Box::pin(async move {
            let Some(new_user) = values.get("user_id").and_then(Value::as_integer) else {
                return Ok(());
            };
            let reassigned: Vec<i64> = previous
                .iter()
                .filter(|row| row.get("user_id").and_then(Value::as_integer) != Some(new_user))
                .filter_map(|row| row.get("id").and_then(Value::as_integer))
                .collect();
            if reassigned.is_empty() {
                return Ok(());
            }
            Self::assigned(environment, &reassigned).await
        })
    }

    fn unlinking<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = (environment, model, ids);
        Box::pin(async { Ok(()) })
    }
}
