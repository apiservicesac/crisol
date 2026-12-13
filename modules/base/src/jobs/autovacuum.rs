use std::sync::Arc;

use crisol_core::BoxFuture;
use crisol_hooks::{JobHandler, JobHandlers, JobRun};
use crisol_orm::sql::{SqlIdentifier, SqlStatement};
use crisol_orm::{Environment, OrmError};

pub struct Autovacuum;

impl Autovacuum {
    pub const NAME: &'static str = "base.autovacuum";
    const SAVEPOINT: &'static str = "crisol_autovacuum";

    async fn run_all(environment: &mut Environment, job: &JobRun) -> Result<(), OrmError> {
        let handlers: Vec<(String, Arc<dyn JobHandler>)> = JobHandlers::of(environment.registry())
            .into_iter()
            .filter(|handler| handler.autovacuum())
            .map(|handler| (handler.name().to_owned(), handler.clone()))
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
