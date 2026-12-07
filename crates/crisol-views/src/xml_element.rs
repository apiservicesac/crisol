use crate::{ViewError, XmlAttribute, XmlNode};

/// An XML element. Nodes inside a tree are addressed by index paths: the
/// positions in `children` to follow from this element (`[]` is the element itself).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct XmlElement {
    pub name: String,
    pub attributes: Vec<XmlAttribute>,
    pub children: Vec<XmlNode>,
}

impl XmlElement {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }

    pub fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|attribute| attribute.name == name)
            .map(|attribute| attribute.value.as_str())
    }

    pub fn required_attribute(&self, name: &str) -> Result<&str, ViewError> {
        self.attribute(name)
            .ok_or_else(|| ViewError::MissingAttribute {
                element: self.name.clone(),
                attribute: name.to_string(),
            })
    }

    /// Replaces the value in place, or appends the attribute when it is new.
    pub fn set_attribute(&mut self, name: &str, value: impl Into<String>) {
        let value = value.into();
        match self
            .attributes
            .iter_mut()
            .find(|attribute| attribute.name == name)
        {
            Some(attribute) => attribute.value = value,
            None => self.attributes.push(XmlAttribute::new(name, value)),
        }
    }

    pub fn remove_attribute(&mut self, name: &str) -> Option<String> {
        let index = self
            .attributes
            .iter()
            .position(|attribute| attribute.name == name)?;
        Some(self.attributes.remove(index).value)
    }

    pub fn child_elements(&self) -> impl Iterator<Item = &XmlElement> {
        self.children.iter().filter_map(XmlNode::as_element)
    }

    /// Concatenation of the direct text children.
    pub fn text(&self) -> String {
        self.children
            .iter()
            .filter_map(|node| match node {
                XmlNode::Text(text) => Some(text.as_str()),
                XmlNode::Element(_) => None,
            })
            .collect()
    }

    pub fn element_at(&self, path: &[usize]) -> Option<&XmlElement> {
        path.iter().try_fold(self, |element, &index| {
            element.children.get(index)?.as_element()
        })
    }

    pub fn element_at_mut(&mut self, path: &[usize]) -> Option<&mut XmlElement> {
        path.iter().try_fold(self, |element, &index| {
            element.children.get_mut(index)?.as_element_mut()
        })
    }

    /// Detaches the element at `path`; the root itself cannot be removed.
    pub fn remove_element(&mut self, path: &[usize]) -> Option<XmlElement> {
        let (&index, parent_path) = path.split_last()?;
        let parent = self.element_at_mut(parent_path)?;
        parent.children.get(index)?.as_element()?;
        parent.children.remove(index).into_element()
    }

    /// Paths of this element and all its descendant elements, in document order.
    pub fn element_paths(&self) -> Vec<Vec<usize>> {
        let mut paths = vec![Vec::new()];
        for (index, child) in self.children.iter().enumerate() {
            if let XmlNode::Element(child) = child {
                paths.extend(child.element_paths().into_iter().map(|mut path| {
                    path.insert(0, index);
                    path
                }));
            }
        }
        paths
    }

    /// Drops whitespace-only text from this element and all its descendants.
    pub fn strip_blank_text(&mut self) {
        self.children.retain(|node| !node.is_blank_text());
        for child in &mut self.children {
            if let XmlNode::Element(element) = child {
                element.strip_blank_text();
            }
        }
    }
}
