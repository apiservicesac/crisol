use crate::models::SmsState;
use chrono::Utc;
use crisol_core::{BoxFuture, ExternalIdentifier, FieldValues, Value};
use crisol_jobs::CronTrigger;
use crisol_orm::{Environment, ModelSchema, OrmError, RecordObserver};

use crate::models::Sms;

pub struct SmsQueueTrigger;

impl SmsQueueTrigger {
    pub const CRON: ExternalIdentifier =
        ExternalIdentifier::from_static("sms.ir_cron_sms_scheduler_action");

    pub async fn trigger(environment: &mut Environment) -> Result<(), crisol_orm::OrmError> {
        let Ok(cron_id) = environment.reference(&Self::CRON).await else {
            return Ok(());
        };
        let created = environment
            .as_superuser(async |environment| {
                environment
                    .create(
                        CronTrigger::NAME,
                        vec![
                            FieldValues::new()
                                .with("cron_id", cron_id)
                                .with("call_at", Value::DateTime(Utc::now())),
                        ],
                    )
                    .await
            })
            .await;
        created.map(|_| ())
    }
}

impl RecordObserver for SmsQueueTrigger {
    fn observes(&self, schema: &ModelSchema) -> bool {
        schema.name() == Sms::NAME
    }

    fn previous_fields(&self, schema: &ModelSchema) -> Vec<String> {
        let _ = schema;
        Vec::new()
    }

    fn created<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
        _values: &'a [FieldValues],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = (model, ids);
        Box::pin(Self::trigger(environment))
    }

    fn written<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        previous: &'a [FieldValues],
        values: &'a FieldValues,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = (model, previous);
        Box::pin(async move {
            if values.get("state").and_then(Value::as_text) == Some(SmsState::Outgoing.code()) {
                Self::trigger(environment).await?;
            }
            Ok(())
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
