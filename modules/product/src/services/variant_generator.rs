use std::collections::BTreeMap;

use crisol_core::{Domain, FieldValues, Value};
use crisol_orm::{Environment, ModelSchema, OrmError, SearchOptions};
use serde_json::json;

use crate::models::{Attribute, Product, TemplateAttributeLine, TemplateAttributeValue};

pub struct VariantGenerator;

impl VariantGenerator {
    pub const ALWAYS: &'static str = "always";
    const SEPARATOR: &'static str = ",";

    pub async fn sync(environment: &mut Environment, template_ids: &[i64]) -> Result<(), OrmError> {
        environment
            .as_superuser(async |environment| {
                for template in template_ids {
                    Self::sync_template(environment, *template).await?;
                }
                Ok(())
            })
            .await
    }

    pub fn indices(ids: &[i64]) -> String {
        let mut sorted = ids.to_vec();
        sorted.sort_unstable();
        sorted
            .iter()
            .map(i64::to_string)
            .collect::<Vec<_>>()
            .join(Self::SEPARATOR)
    }

    async fn sync_template(environment: &mut Environment, template: i64) -> Result<(), OrmError> {
        let lines = environment
            .search_read(
                TemplateAttributeLine::NAME,
                &Domain::equal("product_tmpl_id", json!(template)),
                &["attribute_id", "value_ids"],
                &SearchOptions::new(),
            )
            .await?;
        let mut axes: Vec<Vec<i64>> = Vec::new();
        for line in &lines {
            let line_id = line
                .get("id")
                .and_then(Value::as_integer)
                .unwrap_or_default();
            let values = match line.get("value_ids") {
                Some(Value::Ids(ids)) => ids.clone(),
                _ => Vec::new(),
            };
            let ptavs = Self::sync_line_values(environment, line_id, &values).await?;
            let attribute = line
                .get("attribute_id")
                .and_then(Value::as_integer)
                .unwrap_or_default();
            if Self::creates_variants(environment, attribute).await? && !ptavs.is_empty() {
                axes.push(ptavs);
            }
        }
        let mut wanted: Vec<Vec<i64>> = vec![Vec::new()];
        for axis in &axes {
            wanted = wanted
                .iter()
                .flat_map(|combination| {
                    axis.iter().map(move |value| {
                        let mut next = combination.clone();
                        next.push(*value);
                        next
                    })
                })
                .collect();
        }
        let existing = environment
            .search_read(
                Product::NAME,
                &Domain::equal("product_tmpl_id", json!(template))
                    .and(Domain::is_in(ModelSchema::ACTIVE, json!([true, false]))),
                &["combination_indices", ModelSchema::ACTIVE],
                &SearchOptions::new(),
            )
            .await?;
        let mut by_indices: BTreeMap<String, (i64, bool)> = BTreeMap::new();
        for row in &existing {
            let indices = row
                .get("combination_indices")
                .and_then(Value::as_text)
                .unwrap_or_default()
                .to_owned();
            let id = row
                .get("id")
                .and_then(Value::as_integer)
                .unwrap_or_default();
            let active = row.get(ModelSchema::ACTIVE) == Some(&Value::Boolean(true));
            by_indices.entry(indices).or_insert((id, active));
        }
        let wanted_indices: Vec<String> = wanted
            .iter()
            .map(|combination| Self::indices(combination))
            .collect();
        let mut creations = Vec::new();
        let mut reactivate = Vec::new();
        for (combination, indices) in wanted.iter().zip(&wanted_indices) {
            match by_indices.get(indices) {
                Some((_, true)) => {}
                Some((id, false)) => reactivate.push(*id),
                None => creations.push(
                    FieldValues::new()
                        .with("product_tmpl_id", template)
                        .with("combination_indices", indices.as_str())
                        .with(
                            "product_template_attribute_value_ids",
                            Value::Ids(combination.clone()),
                        ),
                ),
            }
        }
        let obsolete: Vec<i64> = by_indices
            .iter()
            .filter(|(indices, (_, active))| *active && !wanted_indices.contains(indices))
            .map(|(_, (id, _))| *id)
            .collect();
        if !creations.is_empty() {
            environment.create(Product::NAME, creations).await?;
        }
        if !reactivate.is_empty() {
            environment
                .browse(Product::NAME, reactivate)
                .write(
                    environment,
                    FieldValues::new().with(ModelSchema::ACTIVE, true),
                )
                .await?;
        }
        if !obsolete.is_empty() {
            environment
                .browse(Product::NAME, obsolete)
                .write(
                    environment,
                    FieldValues::new().with(ModelSchema::ACTIVE, false),
                )
                .await?;
        }
        Ok(())
    }

    async fn sync_line_values(
        environment: &mut Environment,
        line: i64,
        values: &[i64],
    ) -> Result<Vec<i64>, OrmError> {
        let rows = environment
            .search_read(
                TemplateAttributeValue::NAME,
                &Domain::equal("attribute_line_id", json!(line)),
                &["product_attribute_value_id", "ptav_active"],
                &SearchOptions::new(),
            )
            .await?;
        let mut known: BTreeMap<i64, (i64, bool)> = BTreeMap::new();
        for row in &rows {
            if let (Some(value), Some(id)) = (
                row.get("product_attribute_value_id")
                    .and_then(Value::as_integer),
                row.get("id").and_then(Value::as_integer),
            ) {
                known.insert(
                    value,
                    (id, row.get("ptav_active") == Some(&Value::Boolean(true))),
                );
            }
        }
        let mut ptavs = Vec::with_capacity(values.len());
        for value in values {
            match known.get(value) {
                Some((id, true)) => ptavs.push(*id),
                Some((id, false)) => {
                    environment
                        .browse(TemplateAttributeValue::NAME, vec![*id])
                        .write(environment, FieldValues::new().with("ptav_active", true))
                        .await?;
                    ptavs.push(*id);
                }
                None => {
                    let created = environment
                        .create(
                            TemplateAttributeValue::NAME,
                            vec![
                                FieldValues::new()
                                    .with("attribute_line_id", line)
                                    .with("product_attribute_value_id", *value),
                            ],
                        )
                        .await?;
                    ptavs.extend(created.ids());
                }
            }
        }
        let removed: Vec<i64> = known
            .iter()
            .filter(|(value, (_, active))| *active && !values.contains(value))
            .map(|(_, (id, _))| *id)
            .collect();
        if !removed.is_empty() {
            environment
                .browse(TemplateAttributeValue::NAME, removed)
                .write(environment, FieldValues::new().with("ptav_active", false))
                .await?;
        }
        Ok(ptavs)
    }

    async fn creates_variants(
        environment: &mut Environment,
        attribute: i64,
    ) -> Result<bool, OrmError> {
        let rows = environment
            .browse(Attribute::NAME, vec![attribute])
            .read(environment, &["create_variant"])
            .await?;
        Ok(rows
            .first()
            .and_then(|row| row.get("create_variant"))
            .and_then(Value::as_text)
            == Some(Self::ALWAYS))
    }

    pub async fn deduplicate(
        environment: &mut Environment,
        template_ids: &[i64],
    ) -> Result<(), OrmError> {
        environment
            .as_superuser(async |environment| {
                let rows = environment
                    .search_read(
                        Product::NAME,
                        &Domain::is_in("product_tmpl_id", json!(template_ids)),
                        &["product_tmpl_id", "combination_indices"],
                        &crisol_orm::SearchOptions::new()
                            .order(crisol_core::Order::by_descending("id")),
                    )
                    .await?;
                let mut seen = std::collections::BTreeSet::new();
                let mut duplicates = Vec::new();
                for row in &rows {
                    let key = (
                        row.get("product_tmpl_id")
                            .and_then(Value::as_integer)
                            .unwrap_or_default(),
                        row.get("combination_indices")
                            .and_then(Value::as_text)
                            .unwrap_or_default()
                            .to_owned(),
                    );
                    if !seen.insert(key) {
                        duplicates.extend(row.get("id").and_then(Value::as_integer));
                    }
                }
                if duplicates.is_empty() {
                    return Ok(());
                }
                environment
                    .browse(Product::NAME, duplicates)
                    .unlink(environment)
                    .await
            })
            .await
    }
}
