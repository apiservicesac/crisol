use crisol_core::BoxFuture;
use crisol_orm::{Environment, OrmError};

use super::BusRecord;

pub trait BusBackend: Send + Sync {
    fn personal_channels<'a>(
        &'a self,
        environment: &'a mut Environment,
        user_id: i64,
    ) -> BoxFuture<'a, Result<Vec<String>, OrmError>>;

    fn records_after<'a>(
        &'a self,
        environment: &'a mut Environment,
        after: i64,
        channels: Option<&'a [String]>,
        limit: i64,
    ) -> BoxFuture<'a, Result<Vec<BusRecord>, OrmError>>;

    fn last_id<'a>(
        &'a self,
        environment: &'a mut Environment,
    ) -> BoxFuture<'a, Result<i64, OrmError>>;
}
