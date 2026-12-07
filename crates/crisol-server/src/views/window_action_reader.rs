use std::collections::{BTreeMap, HashMap};

use crisol_core::{Domain, DomainOperator, FieldValues, Value};
use crisol_orm::{Environment, Operation, SearchOptions};
use serde_json::{Value as Json, json};

use crate::ApiError;
use crate::request_scope::RequestScope;

/// The window actions a user may open (those whose model they may read), as
/// the web client receives them: names and help in the user's language, the
/// `path` of their URL and their external identifier.
pub(crate) struct WindowActionReader;

impl WindowActionReader {
    pub(crate) const ACTION_MODEL: &'static str = "ir.actions.act_window";
    pub(crate) const IDENTIFIER_MODEL: &'static str = "ir.model.data";
    pub(crate) const MODEL_MODEL: &'static str = "ir.model";
    pub(crate) const CURRENT_TARGET: &'static str = "current";

    /// Readable actions by id.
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
            if !scope.may(&model, Operation::READ).await? {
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
                    "xml_id": xml_ids.get(&id).cloned().map_or(Json::Bool(false), Json::String),
                    "path": Self::text(&row, "path", ""),
                    "name": Self::text(&row, "name", ""),
                    "model": model,
                    "view_modes": view_modes,
                    "domain": serde_json::from_str::<Json>(&Self::text(&row, "domain", "[]")).unwrap_or(json!([])),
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

    /// Every action, the external identifiers and the technical names of the
    /// models actions are bound to, read as the superuser.
    #[allow(clippy::type_complexity)]
    async fn load(
        environment: &mut Environment,
    ) -> Result<(Vec<FieldValues>, HashMap<i64, String>, HashMap<i64, String>), ApiError> {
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
        let xml_ids = Self::xml_ids(environment).await?;
        let binding_models = Self::binding_models(environment, &rows).await?;
        Ok((rows, xml_ids, binding_models))
    }

    /// `model` of each `ir.model` an action is bound to (Odoo's `binding_model_id`), by id.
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
                &Domain::condition("id", DomainOperator::In, json!(model_ids)),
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

    /// `module.name` of every action loaded from a data file, by action id.
    async fn xml_ids(environment: &mut Environment) -> Result<HashMap<i64, String>, ApiError> {
        let domain = Domain::condition("model", DomainOperator::Equal, json!(Self::ACTION_MODEL));
        let rows = environment
            .search_read(
                Self::IDENTIFIER_MODEL,
                &domain,
                &["module", "name", "res_id"],
                &SearchOptions::new(),
            )
            .await?;
        Ok(rows
            .iter()
            .filter_map(|row| {
                let action_id = row.get("res_id").and_then(Value::as_integer)?;
                let module = row.get("module").and_then(Value::as_text)?;
                let name = row.get("name").and_then(Value::as_text)?;
                Some((action_id, format!("{module}.{name}")))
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
