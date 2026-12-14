use std::collections::HashMap;

use crisol_core::Value;
use crisol_orm::{Environment, OrmError};
use serde_json::Value as Json;

use crate::models::TemplateAttributeValue;

pub struct VariantPrices;

impl VariantPrices {
    pub async fn extras(
        environment: &mut Environment,
        rows: &[Json],
    ) -> Result<Vec<f64>, OrmError> {
        let combinations: Vec<Vec<i64>> = rows
            .iter()
            .map(|row| {
                row.get("product_template_attribute_value_ids")
                    .and_then(Json::as_array)
                    .map(|ids| ids.iter().filter_map(Json::as_i64).collect())
                    .unwrap_or_default()
            })
            .collect();
        let mut all: Vec<i64> = combinations.iter().flatten().copied().collect();
        all.sort_unstable();
        all.dedup();
        let extras: HashMap<i64, f64> = if all.is_empty() {
            HashMap::new()
        } else {
            environment
                .as_superuser(async |environment| {
                    environment
                        .browse(TemplateAttributeValue::NAME, all)
                        .read(environment, &["price_extra"])
                        .await
                })
                .await?
                .iter()
                .filter_map(|row| {
                    let id = row.get("id").and_then(Value::as_integer)?;
                    let extra = match row.get("price_extra") {
                        Some(Value::Float(extra)) => *extra,
                        _ => 0.0,
                    };
                    Some((id, extra))
                })
                .collect()
        };
        Ok(combinations
            .iter()
            .map(|ids| {
                ids.iter()
                    .map(|id| extras.get(id).copied().unwrap_or_default())
                    .sum()
            })
            .collect())
    }
}
