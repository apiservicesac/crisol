use crisol_core::BoxFuture;

use super::JobRun;
use crisol_orm::{Environment, OrmError};

pub trait JobHandler: Send + Sync {
    fn name(&self) -> &str;

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        job: &'a JobRun,
    ) -> BoxFuture<'a, Result<(), OrmError>>;

    fn autovacuum(&self) -> bool {
        false
    }
}
