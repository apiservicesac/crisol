use std::collections::HashMap;

use crisol_core::{DomainParser, Value};
use crisol_orm::{ComputeArguments, Environment, OrmError, SearchOptions};
use serde_json::{Value as Json, json};

/// Names of the records and models messages and activities point at.
pub struct DocumentNames;

impl DocumentNames {
    pub const MODEL_MODEL: &'static str = "ir.model";

    /// The model's label in the environment's language (`ir.model.name`),
    /// its technical name when it is not reflected.
    pub async fn model_label(
        environment: &mut Environment,
        model: &str,
    ) -> Result<String, OrmError> {
        let rows = Self::models(environment, &[model.to_owned()]).await?;
        Ok(rows
            .get(model)
            .map(|(_, name)| name.clone())
            .unwrap_or_else(|| model.to_owned()))
    }

    /// `ir.model` id and label of each model.
    async fn models(
        environment: &mut Environment,
        models: &[String],
    ) -> Result<HashMap<String, (i64, String)>, OrmError> {
        let domain = DomainParser::parse(&json!([["model", "in", models]]))?;
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        Self::MODEL_MODEL,
                        &domain,
                        &["id", "model", "name"],
                        &SearchOptions::new(),
                    )
                    .await
            })
            .await;
        Ok(rows?
            .iter()
            .filter_map(|row| {
                Some((
                    row.get("model").and_then(Value::as_text)?.to_owned(),
                    (
                        row.get("id").and_then(Value::as_integer)?,
                        row.get("name")
                            .and_then(Value::as_text)
                            .unwrap_or_default()
                            .to_owned(),
                    ),
                ))
            })
            .collect())
    }

    /// Compute method of `mail.activity.res_model_id`.
    pub async fn model_ids(
        environment: &mut Environment,
        arguments: &Json,
    ) -> Result<Json, OrmError> {
        let records = ComputeArguments::records(arguments);
        let names: Vec<String> = records
            .iter()
            .filter_map(|record| record.get("res_model").and_then(Json::as_str))
            .map(str::to_owned)
            .collect();
        let models = Self::models(environment, &names).await?;
        Ok(Json::Array(
            records
                .iter()
                .map(|record| {
                    record
                        .get("res_model")
                        .and_then(Json::as_str)
                        .and_then(|name| models.get(name))
                        .map_or(Json::Bool(false), |(id, _)| json!(id))
                })
                .collect(),
        ))
    }

    /// Compute method of `mail.activity.res_name`: the record's display name.
    pub async fn names(environment: &mut Environment, arguments: &Json) -> Result<Json, OrmError> {
        let records = ComputeArguments::records(arguments);
        let mut names = Vec::with_capacity(records.len());
        for record in records {
            let model = record.get("res_model").and_then(Json::as_str);
            let res_id = record.get("res_id").and_then(Json::as_i64);
            let name = match (model, res_id) {
                (Some(model), Some(res_id)) if environment.registry().model(model).is_ok() => {
                    environment
                        .display_names(model, &[res_id])
                        .await?
                        .remove(&res_id)
                        .map_or(Json::Bool(false), Json::String)
                }
                _ => Json::Bool(false),
            };
            names.push(name);
        }
        Ok(Json::Array(names))
    }
}
