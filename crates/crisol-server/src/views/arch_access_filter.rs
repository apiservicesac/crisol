use std::collections::BTreeSet;

use crisol_views::XmlElement;

use super::ArchAccess;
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
