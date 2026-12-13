use crisol_core::BoxFuture;

use crate::{Environment, OrmError};

pub trait ChangeObserver: Send + Sync {
    fn models(&self) -> &[&'static str];

    fn changed<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
    ) -> BoxFuture<'a, Result<(), OrmError>>;
}
