use std::collections::BTreeMap;

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use crisol_core::{Domain, FieldValues, Value};
use crisol_orm::SearchOptions;
use serde_json::{Value as JsonValue, json};

use crate::interface_groups::InterfaceGroups;
use crate::request_scope::RequestScope;
use crate::views::WindowActionReader;
use crate::{ApiError, ServerState};

/// `GET /menus`: the menu tree the user may see, with the actions it opens;
/// names are translatable fields read in the user's language. A menu shows
/// when it has no groups or the user has one of them (`InterfaceGroups`:
/// Technical Features only in developer mode), and, without an action, when
/// one of its children shows.
pub(crate) struct MenuEndpoints;

impl MenuEndpoints {
    pub(crate) const MENU_MODEL: &'static str = "ir.ui.menu";

    pub(crate) async fn list(
        State(state): State<ServerState>,
        headers: HeaderMap,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let menus = scope
            .environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        Self::MENU_MODEL,
                        &Domain::all(),
                        &[
                            "name",
                            "parent_id",
                            "sequence",
                            "action_id",
                            "group_ids",
                            "web_icon",
                            "web_icon_color",
                        ],
                        &SearchOptions::new(),
                    )
                    .await
            })
            .await;
        let menus = menus?;
        let actions = WindowActionReader::readable(&mut scope).await?;
        let group_ids = InterfaceGroups::ids(&mut scope).await?;
        let visible: Vec<&FieldValues> = menus
            .iter()
            .filter(|menu| match menu.get("group_ids") {
                Some(Value::Ids(groups)) if !groups.is_empty() => {
                    groups.iter().any(|group| group_ids.contains(group))
                }
                _ => true,
            })
            .collect();
        let tree = Self::children(&visible, None, &actions);
        scope.commit().await?;
        Ok(Json(JsonValue::Array(tree)))
    }

    fn children(
        menus: &[&FieldValues],
        parent: Option<i64>,
        actions: &BTreeMap<i64, JsonValue>,
    ) -> Vec<JsonValue> {
        let mut children: Vec<(i64, JsonValue)> = Vec::new();
        for menu in menus
            .iter()
            .filter(|menu| menu.get("parent_id").and_then(Value::as_integer) == parent)
        {
            let id = menu
                .get("id")
                .and_then(Value::as_integer)
                .unwrap_or_default();
            let action_id = menu.get("action_id").and_then(Value::as_integer);
            let action = action_id
                .and_then(|action_id| actions.get(&action_id))
                .cloned();
            if action_id.is_some() && action.is_none() {
                continue;
            }
            let grandchildren = Self::children(menus, Some(id), actions);
            if action.is_none() && grandchildren.is_empty() {
                continue;
            }
            let sequence = menu
                .get("sequence")
                .and_then(Value::as_integer)
                .unwrap_or_default();
            let name = menu
                .get("name")
                .and_then(Value::as_text)
                .unwrap_or_default();
            children.push((
                sequence,
                json!({
                    "id": id,
                    "name": name,
                    "sequence": sequence,
                    "icon": Self::root_only(parent, menu.get("web_icon")),
                    "color": Self::root_only(parent, menu.get("web_icon_color")),
                    "action": action.unwrap_or(JsonValue::Null),
                    "children": grandchildren,
                }),
            ));
        }
        children.sort_by_key(|(sequence, _)| *sequence);
        children.into_iter().map(|(_, menu)| menu).collect()
    }

    /// App icon and color only make sense on root menus (the home screen apps).
    fn root_only(parent: Option<i64>, value: Option<&Value>) -> JsonValue {
        match (parent, value.and_then(Value::as_text)) {
            (None, Some(text)) => JsonValue::String(text.to_owned()),
            _ => JsonValue::Null,
        }
    }
}
