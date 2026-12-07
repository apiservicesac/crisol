use std::collections::BTreeSet;

use crisol_orm::{FieldAccess, FieldAccessLevel};
use crisol_views::{XmlElement, XmlNode};

use crate::ApiError;
use crate::interface_groups::InterfaceGroups;
use crate::request_scope::RequestScope;

/// Adapts a view to the user before it is sent: hidden fields and their
/// labels disappear,
/// read-only fields become read-only, buttons whose method the user may not
/// run disappear, and so do elements reserved to groups they lack
/// (`groups="base.group_system"`, or those reserved to users without a
/// group, `groups="!base.group_no_one"`; `InterfaceGroups`: Technical Features only
/// in developer mode).
pub(crate) struct ArchAccessFilter;

impl ArchAccessFilter {
    pub(crate) const GROUPS: &'static str = "groups";
    pub(crate) const READONLY: &'static str = "readonly";
    pub(crate) const OBJECT_BUTTON: &'static str = "object";

    pub(crate) async fn apply(
        scope: &mut RequestScope,
        model: &str,
        arch: &mut XmlElement,
    ) -> Result<(), ApiError> {
        let field_access = scope.environment.field_access(model).await?;
        let mut methods = BTreeSet::new();
        Self::object_buttons(arch, &mut methods);
        let mut denied_methods = BTreeSet::new();
        for method in methods {
            let operation = scope
                .environment
                .registry()
                .method(model, &method)
                .ok()
                .and_then(|chain| chain.operation().map(str::to_owned));
            if let Some(operation) = operation
                && !scope.may(model, &operation).await?
            {
                denied_methods.insert(method);
            }
        }
        let filter = ArchAccess {
            field_access: field_access.as_deref(),
            denied_methods: &denied_methods,
            group_xml_ids: &InterfaceGroups::xml_ids(scope),
        };
        filter.filter(arch);
        Ok(())
    }

    fn object_buttons(element: &XmlElement, methods: &mut BTreeSet<String>) {
        for child in element.child_elements() {
            if child.name == "button"
                && child.attribute("type") == Some(Self::OBJECT_BUTTON)
                && let Some(name) = child.attribute("name")
            {
                methods.insert(name.to_owned());
            }
            Self::object_buttons(child, methods);
        }
    }
}

/// What one user may see of a view.
struct ArchAccess<'a> {
    field_access: Option<&'a FieldAccess>,
    denied_methods: &'a BTreeSet<String>,
    group_xml_ids: &'a [&'a str],
}

impl ArchAccess<'_> {
    fn filter(&self, element: &mut XmlElement) {
        element.children.retain(|node| match node {
            XmlNode::Element(child) => self.keeps(child),
            XmlNode::Text(_) => true,
        });
        for node in &mut element.children {
            let Some(child) = node.as_element_mut() else {
                continue;
            };
            if child.name == "field" {
                self.restrict_field(child);
                self.sub_views().filter(child);
            } else {
                self.filter(child);
            }
        }
    }

    fn keeps(&self, element: &XmlElement) -> bool {
        if let Some(groups) = element.attribute(ArchAccessFilter::GROUPS)
            && !self.has_groups(groups)
        {
            return false;
        }
        match element.name.as_str() {
            "field" => element
                .attribute("name")
                .is_none_or(|name| !self.hides(name)),
            "label" => element
                .attribute("for")
                .is_none_or(|name| !self.hides(name)),
            "button" => {
                element.attribute("type") != Some(ArchAccessFilter::OBJECT_BUTTON)
                    || element
                        .attribute("name")
                        .is_none_or(|name| !self.denied_methods.contains(name))
            }
            _ => true,
        }
    }

    /// The sub-views of a relational field (its `<list>`, `<kanban>` or
    /// `<form>`) show records of another model: only their `groups` apply.
    fn sub_views(&self) -> ArchAccess<'_> {
        ArchAccess {
            field_access: None,
            denied_methods: self.denied_methods,
            group_xml_ids: self.group_xml_ids,
        }
    }

    /// Odoo's `groups="a,b,!c"`: one of the groups without `!` (when there
    /// are some) and none of those with it.
    fn has_groups(&self, groups: &str) -> bool {
        let (excluded, required): (Vec<&str>, Vec<&str>) = groups
            .split(',')
            .map(str::trim)
            .filter(|group| !group.is_empty())
            .partition(|group| group.starts_with('!'));
        let has = |group: &str| self.group_xml_ids.contains(&group);
        (required.is_empty() || required.iter().any(|group| has(group)))
            && !excluded.iter().any(|group| has(&group[1..]))
    }

    fn hides(&self, field_name: &str) -> bool {
        self.field_access
            .is_some_and(|access| access.is_hidden(field_name))
    }

    fn restrict_field(&self, field: &mut XmlElement) {
        let read_only = field.attribute("name").is_some_and(|name| {
            self.field_access
                .is_some_and(|access| access.level(name) == FieldAccessLevel::ReadOnly)
        });
        if read_only {
            field.set_attribute(ArchAccessFilter::READONLY, "True");
        }
    }
}
