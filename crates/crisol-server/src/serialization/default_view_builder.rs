use crisol_core::{FieldDefinition, FieldKind};
use crisol_orm::ModelSchema;
use crisol_views::{XmlAttribute, XmlElement, XmlNode};

/// A plain view generated from the fields when a model has no view of a type.
pub struct DefaultViewBuilder;

impl DefaultViewBuilder {
    pub const LIST_COLUMNS: usize = 6;
    /// View types the web client draws itself; their arch is an empty root.
    pub const CLIENT_VIEW_TYPES: [&'static str; 2] = ["field_matrix", "access_explain"];

    pub fn build(schema: &ModelSchema, view_type: &str) -> XmlElement {
        let fields = Self::visible_fields(schema);
        match view_type {
            client if Self::CLIENT_VIEW_TYPES.contains(&client) => {
                Self::element(client, Vec::new())
            }
            "form" => {
                let group = Self::element(
                    "group",
                    fields
                        .iter()
                        .map(|field| Self::field(&field.name))
                        .collect(),
                );
                Self::element("form", vec![Self::element("sheet", vec![group])])
            }
            "kanban" => Self::element("kanban", Self::simple_fields(&fields).take(3).collect()),
            "search" => Self::element("search", Self::simple_fields(&fields).take(1).collect()),
            _ => Self::element(
                "list",
                Self::simple_fields(&fields)
                    .take(Self::LIST_COLUMNS)
                    .collect(),
            ),
        }
    }

    /// `name` first, then the declared order, without magic or sensitive fields.
    fn visible_fields(schema: &ModelSchema) -> Vec<&FieldDefinition> {
        let mut fields: Vec<&FieldDefinition> = schema
            .fields()
            .iter()
            .filter(|field| !ModelSchema::is_magic(&field.name) && !field.sensitive)
            .collect();
        fields.sort_by_key(|field| field.name != "name");
        fields
    }

    fn simple_fields<'a>(
        fields: &'a [&'a FieldDefinition],
    ) -> impl Iterator<Item = XmlElement> + 'a {
        fields
            .iter()
            .filter(|field| {
                !matches!(
                    field.kind,
                    FieldKind::One2many { .. }
                        | FieldKind::Many2many { .. }
                        | FieldKind::Text
                        | FieldKind::Html
                        | FieldKind::Binary
                        | FieldKind::Image { .. }
                        | FieldKind::Properties
                        | FieldKind::Json
                )
            })
            .map(|field| Self::field(&field.name))
    }

    fn field(name: &str) -> XmlElement {
        let mut element = XmlElement::new("field");
        element.attributes.push(XmlAttribute::new("name", name));
        element
    }

    fn element(name: &str, children: Vec<XmlElement>) -> XmlElement {
        let mut element = XmlElement::new(name);
        element.children = children.into_iter().map(XmlNode::Element).collect();
        element
    }
}
