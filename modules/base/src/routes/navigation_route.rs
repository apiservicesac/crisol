use crisol_core::BoxFuture;
use crisol_hooks::{
    ModuleRoute, RouteAccess, RouteAnswer, RouteContract, RouteMethod, RouteRequest, RouteResponse,
};
use crisol_orm::{Environment, OrmError};
use serde_json::{Value as Json, json};

use crate::services::{MenuTree, WindowActionCatalog};

pub struct NavigationRoute;

impl NavigationRoute {
    pub const PATH: &'static str = "/navigation";

    async fn answer(
        environment: &mut Environment,
        request: &RouteRequest,
    ) -> Result<RouteResponse, OrmError> {
        let actions = WindowActionCatalog::readable(environment).await?;
        let menus = MenuTree::visible(environment, &request.group_ids, &actions).await?;
        Ok(RouteResponse::Json(json!({
            "actions": actions.into_values().collect::<Vec<Json>>(),
            "menus": menus,
        })))
    }

    fn window_action_schema() -> Json {
        let text_or_false = json!({ "oneOf": [{ "type": "string" }, { "const": false }] });
        json!({
            "type": "object",
            "required": ["id", "xml_id", "path", "name", "model", "view_modes", "domain", "context", "target", "help", "binding_model"],
            "properties": {
                "id": { "type": "integer" },
                "xml_id": text_or_false,
                "path": { "type": "string", "description": "The segment of the web client's URL" },
                "name": { "type": "string" },
                "model": { "type": "string" },
                "view_modes": { "type": "array", "items": { "type": "string" } },
                "domain": { "type": "array" },
                "context": { "type": "object" },
                "target": { "type": "string", "enum": ["current", "new"] },
                "help": text_or_false,
                "binding_model": text_or_false
            }
        })
    }

    fn menu_schema() -> Json {
        json!({
            "type": "object",
            "required": ["id", "name", "sequence", "icon", "color", "action_id", "children"],
            "properties": {
                "id": { "type": "integer" },
                "name": { "type": "string" },
                "sequence": { "type": "integer" },
                "icon": { "type": ["string", "null"], "description": "A Lucide icon name, root menus only" },
                "color": { "type": ["string", "null"], "description": "Hex color, root menus only" },
                "action_id": { "type": ["integer", "null"], "description": "One of `actions`, null for a menu that only groups others" },
                "children": { "type": "array", "items": { "type": "object" }, "description": "Menus of the same shape" }
            }
        })
    }
}

impl ModuleRoute for NavigationRoute {
    fn method(&self) -> RouteMethod {
        RouteMethod::Get
    }

    fn path(&self) -> &'static str {
        Self::PATH
    }

    fn summary(&self) -> &'static str {
        "The window actions the user may open and the menus that lead to them"
    }

    fn access(&self) -> RouteAccess {
        RouteAccess::User
    }

    fn contract(&self) -> RouteContract {
        RouteContract::new(
            None,
            RouteAnswer::Json(json!({
                "type": "object",
                "required": ["actions", "menus"],
                "properties": {
                    "actions": { "type": "array", "items": Self::window_action_schema(), "description": "Ordered by id" },
                    "menus": { "type": "array", "items": Self::menu_schema(), "description": "Root menus (apps) with their children" }
                }
            })),
        )
    }

    fn handle<'a>(
        &'a self,
        environment: &'a mut Environment,
        request: &'a RouteRequest,
    ) -> BoxFuture<'a, Result<RouteResponse, OrmError>> {
        Box::pin(Self::answer(environment, request))
    }
}
