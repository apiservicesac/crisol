use crisol_views::{XmlElement, XmlNode};
use serde_json::{Map, Value as Json, json};

/// Turns a resolved arch into the JSON tree of the API. The arch comes
/// already translated: views are translated term by term in the database.
pub(crate) struct ArchJsonConverter;

impl ArchJsonConverter {
    pub(crate) fn convert(element: &XmlElement) -> Json {
        let attributes: Map<String, Json> = element
            .attributes
            .iter()
            .map(|attribute| {
                (
                    attribute.name.clone(),
                    Json::String(attribute.value.clone()),
                )
            })
            .collect();
        let children: Vec<Json> = element
            .children
            .iter()
            .filter_map(|child| match child {
                XmlNode::Element(child) => Some(Self::convert(child)),
                XmlNode::Text(text) if !text.trim().is_empty() => {
                    Some(json!({ "text": text.trim() }))
                }
                XmlNode::Text(_) => None,
            })
            .collect();
        json!({ "tag": element.name, "attrs": attributes, "children": children })
    }
}
