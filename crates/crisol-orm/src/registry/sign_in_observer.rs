use crisol_core::BoxFuture;

use crate::{Environment, OrmError};

/// Told when a user signs in, with the address the request reached the
/// server at (`scheme://host`, through trusted proxies): base saves it as
/// `web.base.url` for administrators, as Odoo's `res.users` login does.
/// Registered with `RegistryBuilder::sign_in_observer`.
pub trait SignInObserver: Send + Sync {
    fn signed_in<'a>(
        &'a self,
        environment: &'a mut Environment,
        user_id: i64,
        base_url: Option<&'a str>,
    ) -> BoxFuture<'a, Result<(), OrmError>>;
}
