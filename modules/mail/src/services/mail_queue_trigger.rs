use chrono::Utc;
use crisol_core::{BoxFuture, FieldValues, Value};
use crisol_module_base::services::XmlReferences;
use crisol_orm::{Environment, ModelSchema, OrmError, RecordObserver};

/// Wakes the mail queue up when emails are queued (Odoo's `mail.mail`
/// `create` calling the queue cron's `_trigger`): a trigger makes its
/// scheduled action run at the next tick of the scheduler.
pub struct MailQueueTrigger;

impl MailQueueTrigger {
    pub const MODEL: &'static str = "mail.mail";
    pub const CRON: &'static str = "mail.ir_cron_mail_scheduler_action";
    pub const TRIGGER_MODEL: &'static str = "ir.cron.trigger";
}

impl RecordObserver for MailQueueTrigger {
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
        Box::pin(async move {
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
        })
    }

    fn written<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        previous: &'a [FieldValues],
        values: &'a FieldValues,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = (environment, model, previous, values);
        Box::pin(async { Ok(()) })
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
