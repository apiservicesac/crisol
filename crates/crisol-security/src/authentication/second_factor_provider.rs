use std::collections::HashMap;

use crisol_core::BoxFuture;
use crisol_orm::{Environment, OrmError};

use crate::ClientDescription;

pub trait SecondFactorProvider: Send + Sync {
    fn due<'a>(
        &'a self,
        environment: &'a mut Environment,
        user_id: i64,
        cookies: &'a HashMap<String, String>,
    ) -> BoxFuture<'a, Result<Option<String>, OrmError>>;

    fn prepare<'a>(
        &'a self,
        environment: &'a mut Environment,
        user_id: i64,
        client: &'a ClientDescription,
    ) -> BoxFuture<'a, Result<Option<String>, OrmError>>;
}
