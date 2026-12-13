use crisol_core::BoxFuture;
use crisol_orm::{Environment, OrmError};

use crate::{ClientDescription, SessionOpening, SessionToken};

pub trait SessionObserver: Send + Sync {
    fn opened<'a>(
        &'a self,
        environment: &'a mut Environment,
        opening: &'a SessionOpening<'a>,
    ) -> BoxFuture<'a, Result<(), OrmError>>;

    fn used<'a>(
        &'a self,
        environment: &'a mut Environment,
        token: &'a SessionToken,
        client: &'a ClientDescription,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = (environment, token, client);
        Box::pin(async { Ok(()) })
    }
}
