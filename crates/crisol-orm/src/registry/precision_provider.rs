use std::collections::HashMap;

use crisol_core::BoxFuture;

use crate::{Environment, OrmError};

/// Gives the digits of named decimal precisions (`FieldDigits::Named`),
/// the way `base` reads `decimal.precision`; a name it does not know keeps
/// `FieldDigits::DEFAULT_SCALE` decimals, as Odoo's `precision_get`.
pub trait PrecisionProvider: Send + Sync {
    fn digits<'a>(
        &'a self,
        environment: &'a mut Environment,
        names: &'a [String],
    ) -> BoxFuture<'a, Result<HashMap<String, u32>, OrmError>>;
}
