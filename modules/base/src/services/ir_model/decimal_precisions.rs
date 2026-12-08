use std::collections::HashMap;

use crisol_core::{BoxFuture, Domain, Value};
use crisol_orm::{Environment, OrmError, PrecisionProvider, SearchOptions};
use serde_json::json;

use crate::models::DecimalPrecision;

/// The digits of named precisions read from `decimal.precision`, as the
/// superuser (Odoo's `precision_get`).
pub struct DecimalPrecisions;

impl PrecisionProvider for DecimalPrecisions {
    fn digits<'a>(
        &'a self,
        environment: &'a mut Environment,
        names: &'a [String],
    ) -> BoxFuture<'a, Result<HashMap<String, u32>, OrmError>> {
        Box::pin(async move {
            let rows = environment
                .as_superuser(async |environment| {
                    environment
                        .search_read(
                            DecimalPrecision::NAME,
                            &Domain::is_in("name", json!(names)),
                            &["name", "digits"],
                            &SearchOptions::new(),
                        )
                        .await
                })
                .await?;
            Ok(rows
                .iter()
                .filter_map(|row| {
                    let name = row.get("name").and_then(Value::as_text)?;
                    let digits = row.get("digits").and_then(Value::as_integer)?;
                    Some((name.to_owned(), u32::try_from(digits).unwrap_or_default()))
                })
                .collect())
        })
    }
}
