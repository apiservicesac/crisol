use crisol_core::BoxFuture;

use crate::{Environment, OrmError};

pub trait ModuleMigration: Send + Sync {
    fn version(&self) -> &str;

    fn pre<'a>(&'a self, environment: &'a mut Environment) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = environment;
        Box::pin(async { Ok(()) })
    }

    fn post<'a>(&'a self, environment: &'a mut Environment) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = environment;
        Box::pin(async { Ok(()) })
    }
}
