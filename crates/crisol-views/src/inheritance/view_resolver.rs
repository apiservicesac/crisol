use crate::{ViewDefinition, ViewError, ViewInheritance, XmlElement};

/// Combines a root view with all its extensions, in Odoo's order: children
/// of a view sorted by `(priority, load_order)`, each one immediately followed
/// by its own extensions.
pub struct ViewResolver {
    definitions: Vec<ViewDefinition>,
}

impl ViewResolver {
    pub fn new(definitions: Vec<ViewDefinition>) -> Self {
        Self { definitions }
    }

    /// Resolves the combined arch of the hierarchy `xml_id` belongs to; for an
    /// extension that is the arch of its root view.
    pub fn resolve(&self, xml_id: &str) -> Result<XmlElement, ViewError> {
        let root = self.root_of(xml_id)?;
        self.apply_extensions(root, root.arch.clone())
    }

    fn definition(&self, xml_id: &str) -> Result<&ViewDefinition, ViewError> {
        self.definitions
            .iter()
            .find(|definition| definition.xml_id == xml_id)
            .ok_or_else(|| ViewError::UnknownView {
                xml_id: xml_id.to_string(),
            })
    }

    fn root_of(&self, xml_id: &str) -> Result<&ViewDefinition, ViewError> {
        let mut view = self.definition(xml_id)?;
        let mut visited = vec![view.xml_id.as_str()];
        while let Some(parent_id) = &view.inherit_id {
            if visited.contains(&parent_id.as_str()) {
                return Err(ViewError::InheritanceCycle {
                    xml_id: parent_id.clone(),
                });
            }
            view = self.definition(parent_id)?;
            visited.push(&view.xml_id);
        }
        Ok(view)
    }

    fn apply_extensions(
        &self,
        parent: &ViewDefinition,
        mut arch: XmlElement,
    ) -> Result<XmlElement, ViewError> {
        let mut extensions: Vec<&ViewDefinition> = self
            .definitions
            .iter()
            .filter(|definition| definition.inherit_id.as_deref() == Some(parent.xml_id.as_str()))
            .collect();
        extensions.sort_by_key(|extension| (extension.priority, extension.load_order));
        for extension in extensions {
            arch = ViewInheritance::apply(&arch, &extension.arch).map_err(|source| {
                ViewError::Extension {
                    xml_id: extension.xml_id.clone(),
                    source: Box::new(source),
                }
            })?;
            arch = self.apply_extensions(extension, arch)?;
        }
        Ok(arch)
    }
}
