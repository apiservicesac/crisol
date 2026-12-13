use crisol_core::BoxFuture;
use crisol_orm::{Environment, OrmError};
use serde_json::{Map, Value as Json};

use crate::UserContext;

pub trait SessionInfoProvider: Send + Sync {
    fn describe<'a>(
        &'a self,
        environment: &'a mut Environment,
        user: &'a UserContext,
    ) -> BoxFuture<'a, Result<Map<String, Json>, OrmError>>;
}
