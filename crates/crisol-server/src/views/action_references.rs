use crisol_loader::{ExternalIdentifier, ExternalIdentifierStore, LoaderError};
use crisol_orm::Environment;
use crisol_views::{XmlElement, XmlNode};

use crate::ApiError;
use crate::request_scope::RequestScope;

/// Resolves Odoo's `%(module.xml_id)d` in `<button type="action" name="..">`
/// to the id of the window action, which the web client opens. A button
/// naming an action that does not exist is removed.
pub(crate) struct ActionReferences;

impl ActionReferences {
    pub(crate) const ACTION_BUTTON: &'static str = "action";
    const PREFIX: &'static str = "%(";
    const SUFFIX: &'static str = ")d";

    pub(crate) async fn resolve(
        scope: &mut RequestScope,
        arch: &mut XmlElement,
    ) -> Result<(), ApiError> {
        let mut references = Vec::new();
        Self::collect(arch, &mut references);
        let resolved = scope
            .environment
            .as_superuser(async |environment| Self::lookup_all(environment, references).await)
            .await;
        let resolved = resolved?;
        Self::replace(arch, &resolved);
        Ok(())
    }

    async fn lookup_all(
        environment: &mut Environment,
        references: Vec<String>,
    ) -> Result<Vec<(String, Option<i64>)>, LoaderError> {
        let mut resolved = Vec::with_capacity(references.len());
        for reference in references {
            let found = match ExternalIdentifier::parse(&reference, "") {
                Ok(identifier) => ExternalIdentifierStore::lookup(environment, &identifier)
                    .await?
                    .map(|(_, record_id, _)| record_id),
                Err(_) => None,
            };
            resolved.push((reference, found));
        }
        Ok(resolved)
    }

    /// The `module.xml_id` inside `%(module.xml_id)d`.
    fn reference(name: &str) -> Option<&str> {
        name.strip_prefix(Self::PREFIX)?.strip_suffix(Self::SUFFIX)
    }

    fn is_action_button(element: &XmlElement) -> bool {
        element.name == "button" && element.attribute("type") == Some(Self::ACTION_BUTTON)
    }

    fn collect(element: &XmlElement, references: &mut Vec<String>) {
        for child in element.child_elements() {
            if Self::is_action_button(child)
                && let Some(reference) = child.attribute("name").and_then(Self::reference)
            {
                references.push(reference.to_owned());
            }
            Self::collect(child, references);
        }
    }

    fn replace(element: &mut XmlElement, resolved: &[(String, Option<i64>)]) {
        element.children.retain(|node| {
            let XmlNode::Element(child) = node else {
                return true;
            };
            !Self::is_action_button(child)
                || child
                    .attribute("name")
                    .and_then(Self::reference)
                    .is_none_or(|reference| {
                        resolved
                            .iter()
                            .any(|(known, id)| known == reference && id.is_some())
                    })
        });
        for node in &mut element.children {
            let Some(child) = node.as_element_mut() else {
                continue;
            };
            if Self::is_action_button(child)
                && let Some(id) = child
                    .attribute("name")
                    .and_then(Self::reference)
                    .and_then(|reference| resolved.iter().find(|(known, _)| known == reference))
                    .and_then(|(_, id)| *id)
            {
                child.set_attribute("name", id.to_string());
            }
            Self::replace(child, resolved);
        }
    }
}
