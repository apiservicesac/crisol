use std::collections::{BTreeMap, HashMap};

use crisol_core::{Domain, ExternalIdentifier, FieldValues, StoredDomain, Value};
use crisol_orm::{Environment, ExternalIdentifierStore, Operation, SearchOptions};
use serde_json::{Value as Json, json};

use crate::ApiError;
use crate::request_scope::RequestScope;

pub(crate) struct WindowActionReader;

impl WindowActionReader {
    pub(crate) const ACTION_MODEL: &'static str = "ir.actions.act_window";
    pub(crate) const MODEL_MODEL: &'static str = "ir.model";
    pub(crate) const CURRENT_TARGET: &'static str = "current";

    pub(crate) async fn readable(
        scope: &mut RequestScope,
    ) -> Result<BTreeMap<i64, Json>, ApiError> {
        let loaded = scope
            .environment
            .as_superuser(async |environment| Self::load(environment).await)
            .await;
        let (rows, xml_ids, binding_models) = loaded?;
        let mut actions = BTreeMap::new();
        for row in rows {
            let model = Self::text(&row, "res_model", "");
            if !scope.may(&model, &Operation::Read).await? {
                continue;
            }
            let id = row
                .get("id")
                .and_then(Value::as_integer)
                .unwrap_or_default();
            let view_modes: Vec<String> = Self::text(&row, "view_mode", "list,form")
                .split(',')
                .map(|mode| mode.trim().to_owned())
                .collect();
            actions.insert(
                id,
                json!({
                    "id": id,
                    "xml_id": xml_ids.get(&id).map_or(Json::Bool(false), |xml_id| json!(xml_id)),
                    "path": Self::text(&row, "path", ""),
                    "name": Self::text(&row, "name", ""),
                    "model": model,
                    "view_modes": view_modes,
                    "domain": StoredDomain::parse(&Self::text(&row, "domain", "")).map_or_else(|_| json!([]), |domain| domain.json().clone()),
                    "context": serde_json::from_str::<Json>(&Self::text(&row, "context", "{}")).unwrap_or(json!({})),
                    "target": Self::text(&row, "target", Self::CURRENT_TARGET),
                    "help": row.get("help").and_then(Value::as_text).map_or(Json::Bool(false), |help| Json::String(help.to_owned())),
                    "binding_model": row
                        .get("binding_model_id")
                        .and_then(Value::as_integer)
                        .and_then(|model_id| binding_models.get(&model_id).cloned())
                        .map_or(Json::Bool(false), Json::String),
                }),
            );
        }
        Ok(actions)
    }

    #[allow(clippy::type_complexity)]
    async fn load(
        environment: &mut Environment,
    ) -> Result<
        (
            Vec<FieldValues>,
            HashMap<i64, ExternalIdentifier>,
            HashMap<i64, String>,
        ),
        ApiError,
    > {
        let rows = environment
            .search_read(
                Self::ACTION_MODEL,
                &Domain::all(),
                &[
                    "name",
                    "path",
                    "res_model",
                    "view_mode",
                    "domain",
                    "context",
                    "help",
                    "target",
                    "binding_model_id",
                ],
                &SearchOptions::new(),
            )
            .await?;
        let action_ids: Vec<i64> = rows
            .iter()
            .filter_map(|row| row.get("id").and_then(Value::as_integer))
            .collect();
        let xml_ids =
            ExternalIdentifierStore::identifiers_of(environment, Self::ACTION_MODEL, &action_ids)
                .await?;
        let binding_models = Self::binding_models(environment, &rows).await?;
        Ok((rows, xml_ids, binding_models))
    }

    async fn binding_models(
        environment: &mut Environment,
        rows: &[FieldValues],
    ) -> Result<HashMap<i64, String>, ApiError> {
        let model_ids: Vec<i64> = rows
            .iter()
            .filter_map(|row| row.get("binding_model_id").and_then(Value::as_integer))
            .collect();
        if model_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let models = environment
            .search_read(
                Self::MODEL_MODEL,
                &Domain::is_in("id", json!(model_ids)),
                &["model"],
                &SearchOptions::new(),
            )
            .await?;
        Ok(models
            .iter()
            .filter_map(|row| {
                let id = row.get("id").and_then(Value::as_integer)?;
                let model = row.get("model").and_then(Value::as_text)?;
                Some((id, model.to_owned()))
            })
            .collect())
    }

    fn text(row: &FieldValues, field_name: &str, fallback: &str) -> String {
        row.get(field_name)
            .and_then(Value::as_text)
            .unwrap_or(fallback)
            .to_owned()
    }
}
