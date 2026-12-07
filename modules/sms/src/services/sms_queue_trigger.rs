use chrono::Utc;
use crisol_core::{BoxFuture, FieldValues, Value};
use crisol_module_base::services::XmlReferences;
use crisol_orm::{Environment, ModelSchema, OrmError, RecordObserver};

/// Wakes the SMS queue up when messages are queued (Odoo's `sms.sms`
/// `create` calling the queue cron's `_trigger`): the worker sends them
/// within a second of the commit.
pub struct SmsQueueTrigger;

impl SmsQueueTrigger {
    pub const MODEL: &'static str = "sms.sms";
    pub const CRON: &'static str = "sms.ir_cron_sms_scheduler_action";
    pub const TRIGGER_MODEL: &'static str = "ir.cron.trigger";

    /// Asks the queue's scheduled action to run now.
    pub async fn trigger(environment: &mut Environment) -> Result<(), crisol_orm::OrmError> {
        let Ok(cron_id) = XmlReferences::record_id(environment, Self::CRON).await else {
            return Ok(());
        };
        let created = environment
            .as_superuser(async |environment| {
                environment
                    .create(
                        Self::TRIGGER_MODEL,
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
        schema.name == Self::MODEL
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
            if values.get("state").and_then(Value::as_text) == Some("outgoing") {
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
