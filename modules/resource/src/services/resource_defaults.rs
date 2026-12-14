use crisol_core::{BoxFuture, FieldValues};
use crisol_orm::{DefaultsProvider, Environment, OrmError};

use crate::models::{Calendar, Resource};

/// Schedules and resources work in the user's timezone, or in UTC when the user has none.
pub struct ResourceDefaults;

impl ResourceDefaults {
    pub const FALLBACK_TIMEZONE: &'static str = "UTC";
}

impl DefaultsProvider for ResourceDefaults {
    fn defaults<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
    ) -> BoxFuture<'a, Result<FieldValues, OrmError>> {
        Box::pin(async move {
            if model != Calendar::NAME && model != Resource::NAME {
                return Ok(FieldValues::new());
            }
            let timezone = environment
                .context()
                .timezone()
                .filter(|timezone| !timezone.is_empty())
                .unwrap_or(Self::FALLBACK_TIMEZONE)
                .to_owned();
            Ok(FieldValues::new().with("tz", timezone.as_str()))
        })
    }
}
