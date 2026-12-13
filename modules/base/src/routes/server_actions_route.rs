use crisol_core::{BoxFuture, Domain, FieldValues, Order, Value};
use crisol_hooks::{
    ModuleRoute, RouteAccess, RouteAnswer, RouteContract, RouteMethod, RouteRequest, RouteResponse,
};
use crisol_loader::ReflectedModel;
use crisol_orm::{Environment, ExternalIdentifierStore, Operation, OrmError, SearchOptions};
use serde_json::{Value as Json, json};

use crate::models::ServerAction;

pub struct ServerActionsRoute;

impl ServerActionsRoute {
    pub const PATH: &'static str = "/server-actions";
    const ACTION_BINDING: &'static str = "action";
    const VIEW_TYPES: [&'static str; 2] = ["list", "form"];

    async fn answer(
        environment: &mut Environment,
        request: &RouteRequest,
    ) -> Result<RouteResponse, OrmError> {
        let Some(model) = request.query.get("model").cloned() else {
            return Ok(RouteResponse::BadRequest("`model` is missing".to_owned()));
        };
        let view_type = request.query.get("view_type").map(String::as_str);
        if view_type.is_some_and(|view_type| !Self::VIEW_TYPES.contains(&view_type)) {
            return Ok(RouteResponse::BadRequest(
                "`view_type` is `list` or `form`".to_owned(),
            ));
        }
        if !Self::may_read(environment, &model).await? {
            return Ok(RouteResponse::Json(json!([])));
        }
        let actions = environment
            .as_superuser(async |environment| Self::bound_actions(environment, &model).await)
            .await?;
        let action_ids: Vec<i64> = actions
            .iter()
            .filter_map(|action| action.get("id").and_then(Value::as_integer))
            .collect();
        let xml_ids =
            ExternalIdentifierStore::identifiers_of(environment, ServerAction::NAME, &action_ids)
                .await?;
        let mut listed = Vec::with_capacity(actions.len());
        for action in actions {
            let id = action
                .get("id")
                .and_then(Value::as_integer)
                .unwrap_or_default();
            let groups = match action.get("group_ids") {
                Some(Value::Ids(groups)) => groups.clone(),
                _ => Vec::new(),
            };
            if !groups.is_empty() && !groups.iter().any(|group| request.group_ids.contains(group)) {
                continue;
            }
            let view_types = action
                .get("binding_view_types")
                .and_then(Value::as_text)
                .unwrap_or_default();
            if let Some(view_type) = view_type
                && !view_types
                    .split(',')
                    .any(|listed| listed.trim() == view_type)
            {
                continue;
            }
            listed.push(json!({
                "id": id,
                "xml_id": xml_ids.get(&id).map_or(Json::Bool(false), |xml_id| json!(xml_id)),
                "name": action.get("name").map(Value::to_json),
            }));
        }
        Ok(RouteResponse::Json(Json::Array(listed)))
    }

    async fn may_read(environment: &mut Environment, model: &str) -> Result<bool, OrmError> {
        if environment.registry().model(model).is_err() {
            return Ok(false);
        }
        Ok(environment
            .access_rule(model, &Operation::Read)
            .await?
            .is_none_or(|rule| rule.allowed))
    }

    async fn bound_actions(
        environment: &mut Environment,
        model: &str,
    ) -> Result<Vec<FieldValues>, OrmError> {
        let models = environment
            .search(
                ReflectedModel::NAME,
                &Domain::equal("model", json!(model)),
                &SearchOptions::new().limit(1),
            )
            .await?;
        let Some(model_id) = models.ids().first().copied() else {
            return Ok(Vec::new());
        };
        let domain = Domain::equal("binding_model_id", json!(model_id))
            .and(Domain::equal("binding_type", json!(Self::ACTION_BINDING)));
        environment
            .search_read(
                ServerAction::NAME,
                &domain,
                &["name", "group_ids", "binding_view_types"],
                &SearchOptions::new().order(Order::by("sequence").then_by("name").then_by("id")),
            )
            .await
    }
}

impl ModuleRoute for ServerActionsRoute {
    fn method(&self) -> RouteMethod {
        RouteMethod::Get
    }

    fn path(&self) -> &'static str {
        Self::PATH
    }

    fn summary(&self) -> &'static str {
        "The server actions of the Actions menu of a model"
    }

    fn access(&self) -> RouteAccess {
        RouteAccess::User
    }

    fn contract(&self) -> RouteContract {
        let text_or_false = json!({ "oneOf": [{ "type": "string" }, { "const": false }] });
        RouteContract::new(
            Some(json!({
                "type": "object",
                "required": ["model"],
                "properties": {
                    "model": { "type": "string", "description": "The model of the records" },
                    "view_type": { "type": "string", "enum": ["list", "form"], "description": "Only the actions this view offers" }
                }
            })),
            RouteAnswer::Json(json!({
                "type": "array",
                "items": {
                    "type": "object", "required": ["id", "xml_id", "name"],
                    "properties": {
                        "id": { "type": "integer" }, "xml_id": text_or_false, "name": { "type": "string" }
                    }
                }
            })),
        )
        .refusing(&[400])
    }

    fn handle<'a>(
        &'a self,
        environment: &'a mut Environment,
        request: &'a RouteRequest,
    ) -> BoxFuture<'a, Result<RouteResponse, OrmError>> {
        Box::pin(Self::answer(environment, request))
    }
}
