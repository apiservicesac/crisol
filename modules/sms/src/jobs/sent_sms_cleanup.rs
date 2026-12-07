use crisol_core::BoxFuture;
use crisol_orm::sql::SqlStatement;
use crisol_orm::{Environment, JobHandler, JobRun, OrmError};

/// `sms.sms_gc`: deletes the SMS marked for deletion once sent, in base's
/// daily auto-vacuum (Odoo's `sms.sms._gc_device`); their notifications
/// stay.
pub struct SentSmsCleanup;

impl SentSmsCleanup {
    pub const NAME: &'static str = "sms.sms_gc";

    async fn clean(environment: &mut Environment) -> Result<(), OrmError> {
        environment
            .execute(SqlStatement::without_parameters(
                "DELETE FROM \"sms_sms\" WHERE \"to_delete\" = TRUE".to_owned(),
            ))
            .await?;
        Ok(())
    }
}

impl JobHandler for SentSmsCleanup {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        job: &'a JobRun,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = job;
        Box::pin(Self::clean(environment))
    }

    fn autovacuum(&self) -> bool {
        true
    }
}
