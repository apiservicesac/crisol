use crisol_core::BoxFuture;

use crate::{Environment, OrmError};

/// Told after records of the models it watches are created, written or
/// deleted, whoever does it (superuser included). Registered with
/// `RegistryBuilder::change_observer`; base uses it to invalidate the
/// permission caches of every process.
pub trait ChangeObserver: Send + Sync {
    /// The models it watches.
    fn models(&self) -> &[&'static str];

    fn changed<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
    ) -> BoxFuture<'a, Result<(), OrmError>>;
}
