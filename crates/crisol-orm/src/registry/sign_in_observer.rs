use crisol_core::BoxFuture;

use crate::{Environment, OrmError};

pub trait SignInObserver: Send + Sync {
    fn signed_in<'a>(
        &'a self,
        environment: &'a mut Environment,
        user_id: i64,
        base_url: Option<&'a str>,
    ) -> BoxFuture<'a, Result<(), OrmError>>;
}
