use crate::{ViewError, XPathExpression, XmlDocumentWriter, XmlElement, XmlNode};

/// Applies an extension arch (inheritance specs) to a base arch, like Odoo's
/// `apply_inheritance_specs`.
pub struct ViewInheritance;

impl ViewInheritance {
    const POSITION_ATTRIBUTE: &'static str = "position";
    const DEFAULT_POSITION: &'static str = "inside";
    const MOVE_POSITION: &'static str = "move";
    const DEFAULT_SEPARATOR: &'static str = ",";

    pub fn apply(base: &XmlElement, extension_arch: &XmlElement) -> Result<XmlElement, ViewError> {
        let mut arch = base.clone();
        for spec in Self::specs(extension_arch) {
            Self::apply_spec(&mut arch, spec)?;
        }
        Ok(arch)
    }

    fn specs(extension_arch: &XmlElement) -> Vec<&XmlElement> {
        match extension_arch.name == "data" {
            true => extension_arch
                .child_elements()
                .flat_map(Self::specs)
                .collect(),
            false => vec![extension_arch],
        }
    }

    fn apply_spec(arch: &mut XmlElement, spec: &XmlElement) -> Result<(), ViewError> {
        let mut target = Self::locate(arch, spec)?;
        match spec
            .attribute(Self::POSITION_ATTRIBUTE)
            .unwrap_or(Self::DEFAULT_POSITION)
        {
            "inside" => {
                let content = Self::content(arch, spec, &mut target)?;
                Self::element_mut(arch, &target)?.children.extend(content);
            }
            "after" => {
                let content = Self::content(arch, spec, &mut target)?;
                Self::insert_sibling(arch, &target, 1, content)?;
            }
            "before" => {
                let content = Self::content(arch, spec, &mut target)?;
                Self::insert_sibling(arch, &target, 0, content)?;
            }
            "replace" => {
                let content = Self::content(arch, spec, &mut target)?;
                Self::replace(arch, &target, content)?;
            }
            "attributes" => Self::apply_attributes(Self::element_mut(arch, &target)?, spec)?,
            other => {
                return Err(ViewError::InvalidSpec(format!(
                    "unknown position `{other}`"
                )));
            }
        }
        Ok(())
    }

    /// Finds the first element matched by an `<xpath expr>` spec, or by a
    /// shorthand spec: same tag and every attribute except `position` equal.
    fn locate(arch: &XmlElement, spec: &XmlElement) -> Result<Vec<usize>, ViewError> {
        if spec.name == "xpath" {
            let expression = spec.required_attribute("expr")?;
            return XPathExpression::parse(expression)?
                .evaluate_first(arch)
                .ok_or_else(|| ViewError::TargetNotFound {
                    expression: expression.to_string(),
                });
        }
        arch.element_paths()
            .into_iter()
            .find(|path| {
                arch.element_at(path)
                    .is_some_and(|candidate| Self::matches_shorthand(candidate, spec))
            })
            .ok_or_else(|| ViewError::TargetNotFound {
                expression: Self::describe(spec),
            })
    }

    fn matches_shorthand(candidate: &XmlElement, spec: &XmlElement) -> bool {
        candidate.name == spec.name
            && spec
                .attributes
                .iter()
                .filter(|attribute| attribute.name != Self::POSITION_ATTRIBUTE)
                .all(|attribute| {
                    candidate.attribute(&attribute.name) == Some(attribute.value.as_str())
                })
    }

    fn describe(spec: &XmlElement) -> String {
        let mut locator = XmlElement::new(spec.name.clone());
        locator.attributes = spec
            .attributes
            .iter()
            .filter(|attribute| attribute.name != Self::POSITION_ATTRIBUTE)
            .cloned()
            .collect();
        XmlDocumentWriter::write(&locator)
    }

    /// The spec's children, with `position="move"` locators replaced by the
    /// elements they detach from the arch.
    fn content(
        arch: &mut XmlElement,
        spec: &XmlElement,
        target: &mut [usize],
    ) -> Result<Vec<XmlNode>, ViewError> {
        spec.children
            .iter()
            .map(|node| match node {
                XmlNode::Element(locator)
                    if locator.attribute(Self::POSITION_ATTRIBUTE) == Some(Self::MOVE_POSITION) =>
                {
                    Self::extract(arch, locator, target).map(XmlNode::Element)
                }
                other => Ok(other.clone()),
            })
            .collect()
    }

    /// Detaches the located element and shifts `target` so it still points at
    /// the same element.
    fn extract(
        arch: &mut XmlElement,
        locator: &XmlElement,
        target: &mut [usize],
    ) -> Result<XmlElement, ViewError> {
        let path = Self::locate(arch, locator)?;
        if target.starts_with(&path) {
            return Err(ViewError::InvalidSpec(format!(
                "cannot move `{}` into itself",
                Self::describe(locator)
            )));
        }
        let moved = arch
            .remove_element(&path)
            .ok_or_else(|| ViewError::InvalidSpec("cannot move the root element".into()))?;
        let depth = path.len() - 1;
        if target.len() > depth && target[..depth] == path[..depth] && target[depth] > path[depth] {
            target[depth] -= 1;
        }
        Ok(moved)
    }

    fn insert_sibling(
        arch: &mut XmlElement,
        target: &[usize],
        offset: usize,
        content: Vec<XmlNode>,
    ) -> Result<(), ViewError> {
        let (&index, parent_path) = target.split_last().ok_or_else(|| {
            ViewError::InvalidSpec("cannot insert next to the root element".into())
        })?;
        let insertion = index + offset;
        Self::element_mut(arch, parent_path)?
            .children
            .splice(insertion..insertion, content);
        Ok(())
    }

    fn replace(
        arch: &mut XmlElement,
        target: &[usize],
        content: Vec<XmlNode>,
    ) -> Result<(), ViewError> {
        match target.split_last() {
            Some((&index, parent_path)) => {
                Self::element_mut(arch, parent_path)?
                    .children
                    .splice(index..=index, content);
            }
            None => match <[XmlNode; 1]>::try_from(content) {
                Ok([XmlNode::Element(element)]) => *arch = element,
                _ => {
                    return Err(ViewError::InvalidSpec(
                        "replacing the root element needs exactly one element".into(),
                    ));
                }
            },
        }
        Ok(())
    }

    fn apply_attributes(element: &mut XmlElement, spec: &XmlElement) -> Result<(), ViewError> {
        for attribute_spec in spec
            .child_elements()
            .filter(|child| child.name == "attribute")
        {
            let name = attribute_spec.required_attribute("name")?;
            let value = match attribute_spec.attribute("add").is_some()
                || attribute_spec.attribute("remove").is_some()
            {
                true => Self::combined_value(
                    element.attribute(name).unwrap_or_default(),
                    attribute_spec,
                ),
                false => attribute_spec.text(),
            };
            match value.is_empty() {
                true => {
                    element.remove_attribute(name);
                }
                false => element.set_attribute(name, value),
            }
        }
        Ok(())
    }

    /// Odoo's `add`/`remove`/`separator` editing of a list-valued attribute;
    /// a blank separator splits on any whitespace and joins with one space.
    fn combined_value(current: &str, attribute_spec: &XmlElement) -> String {
        let separator = attribute_spec
            .attribute("separator")
            .unwrap_or(Self::DEFAULT_SEPARATOR);
        let whitespace_separated = separator.trim().is_empty();
        let split = |text: &str| -> Vec<String> {
            match whitespace_separated {
                true => text.split_whitespace().map(str::to_string).collect(),
                false => text
                    .split(separator)
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(str::to_string)
                    .collect(),
            }
        };
        let removed = split(attribute_spec.attribute("remove").unwrap_or_default());
        let added = split(attribute_spec.attribute("add").unwrap_or_default());
        split(current)
            .into_iter()
            .filter(|value| !removed.contains(value))
            .chain(added)
            .collect::<Vec<_>>()
            .join(if whitespace_separated { " " } else { separator })
    }

    fn element_mut<'arch>(
        arch: &'arch mut XmlElement,
        path: &[usize],
    ) -> Result<&'arch mut XmlElement, ViewError> {
        arch.element_at_mut(path).ok_or_else(|| {
            ViewError::InvalidSpec("the target element disappeared while applying the spec".into())
        })
    }
}
