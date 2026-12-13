use crisol_core::{BoxFuture, Domain, FieldValues, Order, Value};
use crisol_hooks::{
    ModuleRoute, RouteAccess, RouteAnswer, RouteContract, RouteMethod, RouteRequest, RouteResponse,
};
use crisol_loader::ModuleCategory;
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::{Value as Json, json};

use crate::models::{Group, GroupPrivilege};

pub struct PrivilegesRoute;

impl PrivilegesRoute {
    pub const PATH: &'static str = "/permissions/privileges";

    async fn answer(environment: &mut Environment) -> Result<RouteResponse, OrmError> {
        let loaded = environment
            .as_superuser(async |environment| Self::load(environment).await)
            .await;
        Ok(RouteResponse::Json(loaded?))
    }

    async fn load(environment: &mut Environment) -> Result<Json, OrmError> {
        let categories = environment
            .search_read(
                ModuleCategory::NAME,
                &Domain::all(),
                &["name", "sequence"],
                &SearchOptions::new(),
            )
            .await?;
        let privileges = environment
            .search_read(
                GroupPrivilege::NAME,
                &Domain::all(),
                &[
                    "name",
                    "description",
                    "placeholder",
                    "sequence",
                    "category_id",
                ],
                &SearchOptions::new(),
            )
            .await?;
        let groups = environment
            .search_read(
                Group::NAME,
                &Domain::all(),
                &[
                    "name",
                    "comment",
                    "sequence",
                    "privilege_id",
                    "implied_ids",
                    "share",
                ],
                &SearchOptions::new().order(Order::by("sequence").then_by("id")),
            )
            .await?;
        let privilege_json = |privilege: &FieldValues| {
            let privilege_id = Self::id(privilege, "id");
            json!({
                "id": privilege_id,
                "name": Self::text(privilege, "name"),
                "description": Self::text(privilege, "description"),
                "placeholder": Self::text(privilege, "placeholder"),
                "groups": groups
                    .iter()
                    .filter(|group| Self::id(group, "privilege_id") == privilege_id)
                    .map(Self::group_json)
                    .collect::<Vec<_>>(),
            })
        };
        let categories: Vec<Json> = categories
            .iter()
            .map(|category| {
                let category_id = Self::id(category, "id");
                json!({
                    "id": category_id,
                    "name": Self::text(category, "name"),
                    "privileges": privileges
                        .iter()
                        .filter(|privilege| Self::id(privilege, "category_id") == category_id)
                        .map(privilege_json)
                        .collect::<Vec<_>>(),
                })
            })
            .filter(|category| {
                category["privileges"]
                    .as_array()
                    .is_some_and(|items| !items.is_empty())
            })
            .collect();
        let other_groups: Vec<Json> = groups
            .iter()
            .filter(|group| Self::id(group, "privilege_id").is_none())
            .map(Self::group_json)
            .collect();
        Ok(json!({ "categories": categories, "other_groups": other_groups }))
    }

    fn group_json(group: &FieldValues) -> Json {
        json!({
            "id": Self::id(group, "id"),
            "name": Self::text(group, "name"),
            "comment": Self::text(group, "comment"),
            "share": group.get("share") == Some(&Value::Boolean(true)),
            "implied_ids": match group.get("implied_ids") {
                Some(Value::Ids(ids)) => json!(ids),
                _ => json!([]),
            },
        })
    }

    fn id(record: &FieldValues, field_name: &str) -> Option<i64> {
        record.get(field_name).and_then(Value::as_integer)
    }

    fn text(record: &FieldValues, field_name: &str) -> Json {
        record
            .get(field_name)
            .and_then(Value::as_text)
            .map_or(Json::Bool(false), |text| json!(text))
    }

    fn schema() -> Json {
        let text_or_false = json!({ "oneOf": [{ "type": "string" }, { "const": false }] });
        let group = json!({
            "type": "object", "required": ["id", "name", "comment", "share", "implied_ids"],
            "properties": {
                "id": { "type": "integer" }, "name": text_or_false, "comment": text_or_false,
                "share": { "type": "boolean" }, "implied_ids": { "type": "array", "items": { "type": "integer" } }
            }
        });
        json!({
            "type": "object", "required": ["categories", "other_groups"],
            "properties": {
                "categories": { "type": "array", "items": {
                    "type": "object", "required": ["id", "name", "privileges"],
                    "properties": {
                        "id": { "type": "integer" },
                        "name": text_or_false,
                        "privileges": { "type": "array", "items": {
                            "type": "object", "required": ["id", "name", "description", "placeholder", "groups"],
                            "properties": {
                                "id": { "type": "integer" }, "name": text_or_false, "description": text_or_false,
                                "placeholder": text_or_false, "groups": { "type": "array", "items": group }
                            }
                        } }
                    }
                } },
                "other_groups": { "type": "array", "items": group }
            }
        })
    }
}

impl ModuleRoute for PrivilegesRoute {
    fn method(&self) -> RouteMethod {
        RouteMethod::Get
    }

    fn path(&self) -> &'static str {
        Self::PATH
    }

    fn summary(&self) -> &'static str {
        "Applications, privileges and groups of the user form"
    }

    fn access(&self) -> RouteAccess {
        RouteAccess::User
    }

    fn contract(&self) -> RouteContract {
        RouteContract::new(None, RouteAnswer::Json(Self::schema()))
    }

    fn handle<'a>(
        &'a self,
        environment: &'a mut Environment,
        request: &'a RouteRequest,
    ) -> BoxFuture<'a, Result<RouteResponse, OrmError>> {
        let _ = request;
        Box::pin(Self::answer(environment))
    }
}
