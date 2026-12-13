use std::collections::{BTreeMap, HashMap};

use crisol_core::{Domain, FieldValues, Value};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::{Value as Json, json};

use crate::models::Menu;

pub struct MenuTree<'a> {
    children: HashMap<Option<i64>, Vec<&'a FieldValues>>,
    actions: &'a BTreeMap<i64, Json>,
}

impl<'a> MenuTree<'a> {
    pub async fn visible(
        environment: &mut Environment,
        group_ids: &[i64],
        actions: &BTreeMap<i64, Json>,
    ) -> Result<Vec<Json>, OrmError> {
        let menus = environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        Menu::NAME,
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
            .await?;
        let mut children: HashMap<Option<i64>, Vec<&FieldValues>> = HashMap::new();
        for menu in menus.iter().filter(|menu| Self::allowed(menu, group_ids)) {
            let parent = menu.get("parent_id").and_then(Value::as_integer);
            children.entry(parent).or_default().push(menu);
        }
        let tree = MenuTree { children, actions };
        Ok(tree.branch(None))
    }

    fn allowed(menu: &FieldValues, group_ids: &[i64]) -> bool {
        match menu.get("group_ids") {
            Some(Value::Ids(groups)) if !groups.is_empty() => {
                groups.iter().any(|group| group_ids.contains(group))
            }
            _ => true,
        }
    }

    fn branch(&self, parent: Option<i64>) -> Vec<Json> {
        let mut branch: Vec<(i64, i64, Json)> = Vec::new();
        for menu in self.children.get(&parent).into_iter().flatten() {
            let id = menu
                .get("id")
                .and_then(Value::as_integer)
                .unwrap_or_default();
            let action_id = menu.get("action_id").and_then(Value::as_integer);
            let openable = action_id.filter(|action_id| self.actions.contains_key(action_id));
            if action_id.is_some() && openable.is_none() {
                continue;
            }
            let children = self.branch(Some(id));
            if openable.is_none() && children.is_empty() {
                continue;
            }
            let sequence = menu
                .get("sequence")
                .and_then(Value::as_integer)
                .unwrap_or_default();
            branch.push((
                sequence,
                id,
                json!({
                    "id": id,
                    "name": menu.get("name").and_then(Value::as_text).unwrap_or_default(),
                    "sequence": sequence,
                    "icon": Self::root_only(parent, menu.get("web_icon")),
                    "color": Self::root_only(parent, menu.get("web_icon_color")),
                    "action_id": openable,
                    "children": children,
                }),
            ));
        }
        branch.sort_by_key(|(sequence, id, _)| (*sequence, *id));
        branch.into_iter().map(|(_, _, menu)| menu).collect()
    }

    fn root_only(parent: Option<i64>, value: Option<&Value>) -> Json {
        match (parent, value.and_then(Value::as_text)) {
            (None, Some(text)) => Json::String(text.to_owned()),
            _ => Json::Null,
        }
    }
}
