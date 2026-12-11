use crate::{DataField, DataValue, ViewError, XmlAttribute, XmlElement, XmlNode};

/// A `<record id model>` of a data file.
#[derive(Debug, Clone, PartialEq)]
pub struct DataRecord {
    pub xml_id: String,
    pub model: String,
    pub fields: Vec<DataField>,
    /// Inside `<data noupdate="1">` (or a `noupdate` root): created once,
    /// never written again by module updates.
    pub noupdate: bool,
}

impl DataRecord {
    pub(crate) fn from_element(element: &XmlElement, noupdate: bool) -> Result<Self, ViewError> {
        let xml_id = element.required_attribute("id")?.to_string();
        let fields = element
            .child_elements()
            .map(|child| match child.name.as_str() {
                "field" => DataField::from_element(child),
                other => Err(ViewError::InvalidDataFile(format!(
                    "record `{xml_id}`: unexpected element <{other}>"
                ))),
            })
            .collect::<Result<_, _>>()?;
        Ok(Self {
            model: element.required_attribute("model")?.to_string(),
            xml_id,
            fields,
            noupdate,
        })
    }

    pub const VIEW_MODEL: &'static str = "ir.ui.view";
    const TEMPLATE_ROOT: &'static str = "t";
    const TEMPLATE_NAME: &'static str = "t-name";
    const EXTENSION_ROOT: &'static str = "data";
    const TEMPLATE_ATTRIBUTES: [&'static str; 6] =
        ["id", "name", "inherit_id", "priority", "active", "primary"];

    /// A QWeb `<template id inherit_id priority active>`: an `ir.ui.view`
    /// whose arch is `<t t-name="id">` around the template's content, or,
    /// for an extension (`inherit_id`), its inheritance specs in `<data>`.
    pub fn from_template(element: &XmlElement, noupdate: bool) -> Result<Self, ViewError> {
        let xml_id = element.required_attribute("id")?.to_string();
        if let Some(attribute) = element
            .attributes
            .iter()
            .find(|attribute| !Self::TEMPLATE_ATTRIBUTES.contains(&attribute.name.as_str()))
        {
            return Err(ViewError::InvalidDataFile(format!(
                "template `{xml_id}`: unsupported attribute `{}`",
                attribute.name
            )));
        }
        if element.attribute("primary").is_some() {
            return Err(ViewError::InvalidDataFile(format!(
                "template `{xml_id}`: primary templates are not supported"
            )));
        }
        let field = |name: &str, value: DataValue| DataField {
            name: name.to_string(),
            value,
            language: None,
        };
        let inherit_id = element.attribute("inherit_id");
        let arch = match inherit_id {
            Some(_) => {
                let mut specs = XmlElement::new(Self::EXTENSION_ROOT);
                specs.children = element
                    .children
                    .iter()
                    .filter(|node| !node.is_blank_text())
                    .cloned()
                    .collect::<Vec<XmlNode>>();
                specs
            }
            None => {
                let mut root = XmlElement::new(Self::TEMPLATE_ROOT);
                root.attributes
                    .push(XmlAttribute::new(Self::TEMPLATE_NAME, xml_id.clone()));
                root.children = element.children.clone();
                root
            }
        };
        let mut fields = vec![
            field(
                "name",
                DataValue::Text(element.attribute("name").unwrap_or(&xml_id).to_string()),
            ),
            field("arch", DataValue::Xml(arch)),
        ];
        if let Some(parent) = inherit_id {
            fields.push(field(
                "inherit_id",
                DataValue::Reference(parent.to_string()),
            ));
        }
        if let Some(priority) = element.attribute("priority") {
            let priority = DataValue::parse_scalar("int", priority).ok_or_else(|| {
                ViewError::InvalidDataFile(format!(
                    "template `{xml_id}`: priority `{priority}` is not an integer"
                ))
            })?;
            fields.push(field("priority", priority));
        }
        if let Some(active) = element.attribute("active") {
            let active = DataValue::parse_boolean(active).ok_or_else(|| {
                ViewError::InvalidDataFile(format!(
                    "template `{xml_id}`: active `{active}` is not a boolean"
                ))
            })?;
            fields.push(field("active", DataValue::Boolean(active)));
        }
        Ok(Self {
            xml_id,
            model: Self::VIEW_MODEL.to_string(),
            fields,
            noupdate,
        })
    }

    /// The value of a field, not counting its translations.
    pub fn field(&self, name: &str) -> Option<&DataValue> {
        self.fields
            .iter()
            .find(|field| field.name == name && field.language.is_none())
            .map(|field| &field.value)
    }
}
