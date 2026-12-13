use std::collections::HashMap;

use crisol_core::BoxFuture;

use crate::{Environment, OrmError};

pub trait PrecisionProvider: Send + Sync {
    fn digits<'a>(
        &'a self,
        environment: &'a mut Environment,
        names: &'a [String],
    ) -> BoxFuture<'a, Result<HashMap<String, u32>, OrmError>>;
}
