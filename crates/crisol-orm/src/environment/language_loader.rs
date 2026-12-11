use crisol_core::BoxFuture;

use crate::{Environment, OrmError};

pub trait LanguageLoader: Send + Sync {
    fn load<'a>(
        &'a self,
        environment: &'a mut Environment,
        codes: &'a [String],
    ) -> BoxFuture<'a, Result<(), OrmError>>;
}
