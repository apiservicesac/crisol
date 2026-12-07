use std::sync::Arc;

use crisol_core::BoxFuture;
use crisol_orm::sql::{SqlIdentifier, SqlStatement};
use crisol_orm::{Environment, JobHandler, JobRun, OrmError};

/// `base.autovacuum`, the handler of Odoo's "Base: Auto-vacuum internal
/// data" scheduled action: runs every job handler that declares itself an
/// autovacuum one (Odoo's `@api.autovacuum`), each in a savepoint, so one
/// that fails is rolled back and logged without stopping the others.
pub struct Autovacuum;

impl Autovacuum {
    pub const NAME: &'static str = "base.autovacuum";
    const SAVEPOINT: &'static str = "crisol_autovacuum";

    async fn run_all(environment: &mut Environment, job: &JobRun) -> Result<(), OrmError> {
        let handlers: Vec<(String, Arc<dyn JobHandler>)> = environment
            .registry()
            .job_handlers()
            .filter(|(_, handler)| handler.autovacuum())
            .map(|(name, handler)| (name.to_owned(), handler.clone()))
            .collect();
        for (name, handler) in handlers {
            Self::savepoint(environment, "SAVEPOINT").await?;
            match handler.run(environment, job).await {
                Ok(()) => Self::savepoint(environment, "RELEASE SAVEPOINT").await?,
                Err(error) => {
                    tracing::warn!(handler = %name, %error, "autovacuum failed");
                    Self::savepoint(environment, "ROLLBACK TO SAVEPOINT").await?;
                }
            }
        }
        Ok(())
    }

    async fn savepoint(environment: &mut Environment, command: &str) -> Result<(), OrmError> {
        environment
            .execute(SqlStatement::without_parameters(format!(
                "{command} {}",
                SqlIdentifier::quote(Self::SAVEPOINT)?
            )))
            .await?;
        Ok(())
    }
}

impl JobHandler for Autovacuum {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        job: &'a JobRun,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::run_all(environment, job))
    }
}
