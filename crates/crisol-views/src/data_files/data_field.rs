use crate::{DataValue, ViewError, XmlElement, XmlNode};

/// A `<field>` of a `<record>`. With `lang="es_PE"` it is the translation
/// of a translatable field's value in that language.
#[derive(Debug, Clone, PartialEq)]
pub struct DataField {
    pub name: String,
    pub value: DataValue,
    pub language: Option<String>,
}

impl DataField {
    const ALLOWED_ATTRIBUTES: [&'static str; 5] = ["name", "ref", "refs", "type", "lang"];
    const WRAPPER_ELEMENT: &'static str = "data";

    pub(crate) fn from_element(element: &XmlElement) -> Result<Self, ViewError> {
        let name = element.required_attribute("name")?.to_string();
        let invalid =
            |reason: String| ViewError::InvalidDataFile(format!("field `{name}`: {reason}"));
        if let Some(attribute) = element
            .attributes
            .iter()
            .find(|attribute| !Self::ALLOWED_ATTRIBUTES.contains(&attribute.name.as_str()))
        {
            return Err(invalid(format!(
                "unsupported attribute `{}`",
                attribute.name
            )));
        }
        if let Some(references) = element.attribute("refs") {
            if element.attribute("ref").is_some()
                || element.attribute("type").is_some()
                || element.attribute("lang").is_some()
            {
                return Err(invalid("`refs` excludes `ref`, `type` and `lang`".into()));
            }
            let references = references
                .split(',')
                .map(str::trim)
                .filter(|reference| !reference.is_empty())
                .map(str::to_string)
                .collect();
            return Ok(Self {
                name,
                value: DataValue::References(references),
                language: None,
            });
        }
        let value = match (element.attribute("ref"), element.attribute("type")) {
            (Some(_), Some(_)) => return Err(invalid("`ref` and `type` are exclusive".into())),
            (Some(reference), None) => DataValue::Reference(reference.to_string()),
            (None, Some("xml")) => DataValue::Xml(
                Self::xml_value(element)
                    .ok_or_else(|| invalid("`type=\"xml\"` needs an element".into()))?,
            ),
            (None, Some(value_type)) => {
                let text = element.text();
                DataValue::parse_scalar(value_type, text.trim())
                    .ok_or_else(|| invalid(format!("cannot read `{text}` as `{value_type}`")))?
            }
            (None, None) if element.child_elements().next().is_some() => {
                return Err(invalid("XML content needs `type=\"xml\"`".into()));
            }
            (None, None) => DataValue::Text(element.text()),
        };
        let language = element.attribute("lang").map(str::to_string);
        if language.is_some() && !matches!(value, DataValue::Text(_) | DataValue::Xml(_)) {
            return Err(invalid("`lang` is only valid on text values".into()));
        }
        Ok(Self {
            name,
            value,
            language,
        })
    }

    /// The single child element, or a `<data>` wrapper around several children.
    fn xml_value(element: &XmlElement) -> Option<XmlElement> {
        match element.children.as_slice() {
            [] => None,
            [XmlNode::Element(single)] => Some(single.clone()),
            children => {
                element.child_elements().next()?;
                let mut wrapper = XmlElement::new(Self::WRAPPER_ELEMENT);
                wrapper.children = children.to_vec();
                Some(wrapper)
            }
        }
    }
}
