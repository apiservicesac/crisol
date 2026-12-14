use crisol_core::{BoxFuture, FieldValues, Value};
use crisol_orm::{Environment, ModelSchema, OrmError, RecordObserver};

use super::VariantGenerator;
use crate::models::{Product, Template, TemplateAttributeLine};

pub struct VariantObserver;

impl VariantObserver {
    const OBSERVED: [&'static str; 3] =
        [Template::NAME, TemplateAttributeLine::NAME, Product::NAME];
    const LINE_FIELDS: [&'static str; 2] = ["value_ids", "attribute_id"];

    async fn templates_of_lines(
        environment: &mut Environment,
        ids: Vec<i64>,
    ) -> Result<Vec<i64>, OrmError> {
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(TemplateAttributeLine::NAME, ids)
                    .read(environment, &["product_tmpl_id"])
                    .await
            })
            .await?;
        let mut templates: Vec<i64> = rows
            .iter()
            .filter_map(|row| row.get("product_tmpl_id").and_then(Value::as_integer))
            .collect();
        templates.sort_unstable();
        templates.dedup();
        Ok(templates)
    }
}

impl RecordObserver for VariantObserver {
    fn observes(&self, schema: &ModelSchema) -> bool {
        Self::OBSERVED.contains(&schema.name())
    }

    fn previous_fields(&self, _schema: &ModelSchema) -> Vec<String> {
        Vec::new()
    }

    fn created<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
        values: &'a [FieldValues],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            match model {
                Template::NAME => VariantGenerator::sync(environment, ids).await,
                TemplateAttributeLine::NAME => {
                    let templates = Self::templates_of_lines(environment, ids.to_vec()).await?;
                    VariantGenerator::sync(environment, &templates).await
                }
                _ => {
                    let _ = values;
                    let rows = environment
                        .as_superuser(async |environment| {
                            environment
                                .browse(Product::NAME, ids.to_vec())
                                .read(environment, &["product_tmpl_id"])
                                .await
                        })
                        .await?;
                    let templates: Vec<i64> = rows
                        .iter()
                        .filter_map(|row| row.get("product_tmpl_id").and_then(Value::as_integer))
                        .collect();
                    VariantGenerator::deduplicate(environment, &templates).await
                }
            }
        })
    }

    fn written<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
        previous: &'a [FieldValues],
        values: &'a FieldValues,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            if model != TemplateAttributeLine::NAME
                || !Self::LINE_FIELDS.iter().any(|field| values.contains(field))
            {
                return Ok(());
            }
            let ids = previous
                .iter()
                .filter_map(|row| row.get("id").and_then(Value::as_integer))
                .collect();
            let templates = Self::templates_of_lines(environment, ids).await?;
            VariantGenerator::sync(environment, &templates).await
        })
    }

    fn unlinking<'a>(
        &'a self,
        _environment: &'a mut Environment,
        _model: &'a str,
        _ids: &'a [i64],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async { Ok(()) })
    }
}
