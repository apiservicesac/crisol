use crate::{DeclaredField, ViewError, XmlElement};

/// A `<model name>` (new model) or `<model inherit>` (extension) declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredModel {
    pub name: String,
    pub is_extension: bool,
    pub fields: Vec<DeclaredField>,
}

impl DeclaredModel {
    pub(crate) fn from_element(element: &XmlElement) -> Result<Self, ViewError> {
        let (name, is_extension) = match (element.attribute("name"), element.attribute("inherit")) {
            (Some(name), None) => (name, false),
            (None, Some(name)) => (name, true),
            _ => {
                return Err(ViewError::InvalidDataFile(
                    "<model> needs exactly one of `name` or `inherit`".into(),
                ));
            }
        };
        let fields = element
            .child_elements()
            .map(|child| match child.name == "field" {
                true => DeclaredField::from_element(name, child),
                false => Err(ViewError::InvalidDataFile(format!(
                    "model `{name}`: unexpected element <{}>",
                    child.name
                ))),
            })
            .collect::<Result<_, _>>()?;
        Ok(Self {
            name: name.to_string(),
            is_extension,
            fields,
        })
    }
}
